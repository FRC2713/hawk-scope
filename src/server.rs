//! `hawk-scope serve`: the shared library over HTTP.
//!
//! Every response uses the CLI envelope `{"api_version":1,"ok":...}`. Requests need
//! `Authorization: Bearer <token>` with a token from `hawk-scope token create`. The
//! server listens on loopback by default; put it behind a TLS proxy to share it.
use crate::core::{
    Control, Error, Library, Result,
    history::{Search, Submission},
    knowledge::SaveRequest,
    query::Limits,
    sync::{Operation, OperationOutcome},
};
use axum::{
    Json, Router,
    body::Body,
    extract::{DefaultBodyLimit, Path, Query, Request, State},
    http::{HeaderValue, StatusCode, header},
    middleware::{self, Next},
    response::{IntoResponse, Response},
    routing::{get, post, put},
};
use futures_util::StreamExt;
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use sha2::{Digest, Sha256};
use std::{
    collections::HashMap,
    net::SocketAddr,
    path::PathBuf,
    sync::{Arc, Mutex},
    time::{Duration, Instant},
};
use tokio::{io::AsyncWriteExt, sync::Semaphore};

/// Largest original log accepted for upload.
const MAX_ORIGINAL_BYTES: u64 = 4 << 30;
/// How long a verified token is trusted before the catalog is checked again.
const TOKEN_TTL: Duration = Duration::from_secs(60);
/// How long a change set stays available for download.
const CHANGE_SET_TTL: Duration = Duration::from_secs(3600);
const QUERY_TIMEOUT: Duration = Duration::from_secs(120);
const WRITE_TIMEOUT: Duration = Duration::from_secs(1800);

#[derive(Debug, Clone)]
pub struct ServerOptions {
    pub library: PathBuf,
    pub listen: SocketAddr,
    /// Uploads and change sets waiting for download.
    pub work: PathBuf,
    /// Queries that may run at once; each can use up to the query memory limit.
    pub query_slots: usize,
}

struct AppState {
    library: Library,
    work: PathBuf,
    queries: Semaphore,
    tokens: Mutex<HashMap<String, Instant>>,
}

/// A running server; dropping it does not stop it, call [`RunningServer::stop`].
pub struct RunningServer {
    pub address: SocketAddr,
    shutdown: Option<tokio::sync::oneshot::Sender<()>>,
    thread: Option<std::thread::JoinHandle<Result<()>>>,
}
impl RunningServer {
    pub fn stop(mut self) -> Result<()> {
        if let Some(shutdown) = self.shutdown.take() {
            let _ = shutdown.send(());
        }
        self.join()
    }
    fn join(&mut self) -> Result<()> {
        match self.thread.take().map(|t| t.join()) {
            Some(Ok(result)) => result,
            Some(Err(_)) => Err(Error::new("internal", "Server thread panicked")),
            None => Ok(()),
        }
    }
}

/// Start serving on a background thread.
pub fn start(options: ServerOptions) -> Result<RunningServer> {
    if !options.library.join("catalog.sqlite").is_file() {
        return Err(Error::new(
            "missing_library",
            "Choose an existing library to share",
        ));
    }
    if options.query_slots == 0 {
        return Err(Error::new(
            "invalid_arguments",
            "Allow at least one query at a time",
        ));
    }
    for directory in ["uploads", "changes"] {
        std::fs::create_dir_all(options.work.join(directory))?;
    }
    let runtime = tokio::runtime::Builder::new_multi_thread()
        .enable_all()
        .build()?;
    let listener = runtime.block_on(tokio::net::TcpListener::bind(options.listen))?;
    let address = listener.local_addr()?;
    let state = Arc::new(AppState {
        library: Library::open(&options.library)?,
        work: options.work,
        queries: Semaphore::new(options.query_slots),
        tokens: Mutex::new(HashMap::new()),
    });
    let (shutdown, stopped) = tokio::sync::oneshot::channel::<()>();
    let thread = std::thread::spawn(move || {
        runtime.block_on(async move {
            axum::serve(listener, router(state))
                .with_graceful_shutdown(async {
                    let _ = stopped.await;
                })
                .await
                .map_err(Error::from)
        })
    });
    Ok(RunningServer {
        address,
        shutdown: Some(shutdown),
        thread: Some(thread),
    })
}

/// Serve until `stop` is set, for example by the caller's Ctrl+C handler.
pub fn serve(options: ServerOptions, stop: &std::sync::atomic::AtomicBool) -> Result<()> {
    let server = start(options)?;
    eprintln!("Sharing on http://{}", server.address);
    while !stop.load(std::sync::atomic::Ordering::SeqCst) {
        std::thread::sleep(Duration::from_millis(200));
    }
    server.stop()
}

fn router(state: Arc<AppState>) -> Router {
    Router::new()
        .route("/v1/status", get(status))
        .route("/v1/runtime", get(runtime))
        .route("/v1/catalog/{kind}", get(catalog))
        .route("/v1/schema", get(schema))
        .route("/v1/names", get(names))
        .route("/v1/search", get(search))
        .route("/v1/query", post(query))
        .route("/v1/history", get(history_search))
        .route("/v1/history/{id}", get(history_get))
        .route("/v1/knowledge", get(knowledge_search).post(knowledge_save))
        .route("/v1/knowledge/{id}", get(knowledge_get))
        .route("/v1/knowledge/operations/{id}", get(knowledge_operation))
        .route(
            "/v1/originals/{sha256}",
            put(upload).layer(DefaultBodyLimit::disable()),
        )
        .route(
            "/v1/operations",
            post(operations).layer(DefaultBodyLimit::max(64 << 20)),
        )
        .route("/v1/changes", get(changes))
        .route("/v1/changes/{id}/{*path}", get(change_file))
        .layer(middleware::from_fn_with_state(state.clone(), authorize))
        .with_state(state)
}

fn status_for(code: &str) -> StatusCode {
    match code {
        "unauthorized" => StatusCode::UNAUTHORIZED,
        "missing_entity" | "missing_library" | "not_found" => StatusCode::NOT_FOUND,
        "conflict" | "stale_revision" | "stale_candidate" | "stale_cursor" | "push_required"
        | "operation_reused" | "replica_diverged" => StatusCode::CONFLICT,
        "cancelled" => StatusCode::SERVICE_UNAVAILABLE,
        "timeout" => StatusCode::GATEWAY_TIMEOUT,
        "database" | "io" | "disk_full" | "indeterminate" | "serialization" | "internal"
        | "commit_uncertain" | "publication_failed" => StatusCode::INTERNAL_SERVER_ERROR,
        _ => StatusCode::BAD_REQUEST,
    }
}

fn envelope(result: Result<Value>) -> Response {
    match result {
        Ok(data) => Json(json!({"api_version":1,"ok":true,"data":data})).into_response(),
        Err(error) => {
            let status = status_for(&error.code);
            let mut response = (
                status,
                Json(json!({"api_version":1,"ok":false,"error":error})),
            )
                .into_response();
            if status == StatusCode::UNAUTHORIZED {
                response
                    .headers_mut()
                    .insert(header::WWW_AUTHENTICATE, HeaderValue::from_static("Bearer"));
            }
            response
        }
    }
}

fn value<T: Serialize>(v: T) -> Result<Value> {
    serde_json::to_value(v).map_err(|e| Error::new("serialization", e))
}

/// Cancels the work when the client disconnects before it finishes.
struct CancelOnDrop(Option<Control>);
impl Drop for CancelOnDrop {
    fn drop(&mut self) {
        if let Some(control) = self.0.take() {
            control.cancel();
        }
    }
}

/// Run library work on a blocking thread with a deadline.
async fn blocking<T: Serialize + Send + 'static>(
    state: &Arc<AppState>,
    timeout: Duration,
    work: impl FnOnce(&Library, &Control) -> Result<T> + Send + 'static,
) -> Result<Value> {
    let control = Control::try_new(timeout)?;
    let mut guard = CancelOnDrop(Some(control.clone()));
    let library = state.library.clone();
    let result = tokio::task::spawn_blocking(move || work(&library, &control).and_then(value))
        .await
        .map_err(|e| Error::new("internal", e));
    guard.0 = None;
    result?
}

async fn authorize(State(state): State<Arc<AppState>>, request: Request, next: Next) -> Response {
    let secret = request
        .headers()
        .get(header::AUTHORIZATION)
        .and_then(|v| v.to_str().ok())
        .and_then(|v| v.strip_prefix("Bearer "))
        .map(str::to_owned);
    let Some(secret) = secret else {
        return envelope(Err(Error::new(
            "unauthorized",
            "Sign in with a Hawk Scope token",
        )));
    };
    let key = crate::core::access::hash(&secret);
    let cached = state
        .tokens
        .lock()
        .expect("token cache lock")
        .get(&key)
        .is_some_and(|verified| verified.elapsed() < TOKEN_TTL);
    if !cached {
        let valid = blocking(&state, Duration::from_secs(30), move |library, c| {
            library.verify_token(&secret, c).map(|t| t.is_some())
        })
        .await;
        match valid {
            Ok(Value::Bool(true)) => {
                state
                    .tokens
                    .lock()
                    .expect("token cache lock")
                    .insert(key, Instant::now());
            }
            Ok(_) => {
                return envelope(Err(Error::new(
                    "unauthorized",
                    "This token isn't valid. Ask for a new one",
                )));
            }
            Err(error) => return envelope(Err(error)),
        }
    }
    next.run(request).await
}

async fn status(State(state): State<Arc<AppState>>) -> Response {
    envelope(blocking(&state, QUERY_TIMEOUT, |l, c| l.sync_status(c)).await)
}

async fn runtime(State(state): State<Arc<AppState>>) -> Response {
    envelope(blocking(&state, QUERY_TIMEOUT, |l, c| l.runtime_info(c)).await)
}

#[derive(Deserialize)]
struct RobotFilter {
    robot: Option<String>,
}

async fn catalog(
    State(state): State<Arc<AppState>>,
    Path(kind): Path<String>,
    Query(filter): Query<RobotFilter>,
) -> Response {
    envelope(
        blocking(&state, QUERY_TIMEOUT, move |l, c| {
            l.discover(&kind, filter.robot.as_deref(), c)
        })
        .await,
    )
}

async fn schema(State(state): State<Arc<AppState>>, Query(filter): Query<RobotFilter>) -> Response {
    envelope(
        blocking(&state, QUERY_TIMEOUT, move |l, c| {
            let robot = filter
                .robot
                .ok_or_else(|| Error::new("invalid_arguments", "Choose a robot"))?;
            if l.discover("robots", Some(&robot), c)?.rows.is_empty() {
                return Err(Error::new("missing_entity", "Robot does not exist"));
            }
            Ok(json!({
                "relation": format!("lake.raw.robot_{robot}"),
                "fields": l.discover("fields", Some(&robot), c)?,
                "signal_names": l.discover("signal_names", Some(&robot), c)?,
            }))
        })
        .await,
    )
}

async fn names(State(state): State<Arc<AppState>>, Query(filter): Query<RobotFilter>) -> Response {
    envelope(
        blocking(&state, QUERY_TIMEOUT, move |l, c| {
            l.readable_names(filter.robot.as_deref(), c)
        })
        .await,
    )
}

#[derive(Deserialize)]
struct SessionSearch {
    text: String,
    robot: Option<String>,
}

async fn search(State(state): State<Arc<AppState>>, Query(q): Query<SessionSearch>) -> Response {
    envelope(
        blocking(&state, QUERY_TIMEOUT, move |l, c| {
            l.search_sessions(&q.text, q.robot.as_deref(), c)
        })
        .await,
    )
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct QueryRequest {
    sql: String,
    max_rows: Option<usize>,
    max_bytes: Option<usize>,
    name: Option<String>,
    robot: Option<String>,
    session: Option<String>,
    source: Option<String>,
}

async fn query(State(state): State<Arc<AppState>>, Json(request): Json<QueryRequest>) -> Response {
    let Ok(_slot) = state.queries.acquire().await else {
        return envelope(Err(Error::new("internal", "Query slots closed")));
    };
    let result = blocking(&state, QUERY_TIMEOUT, move |l, c| {
        let defaults = Limits::default();
        let mut submission = Submission::new(
            request.sql,
            "api",
            Limits {
                rows: request.max_rows.unwrap_or(defaults.rows),
                bytes: request.max_bytes.unwrap_or(defaults.bytes),
            },
        );
        submission.name = request.name;
        submission.requested_context.robot_id = request.robot;
        submission.requested_context.session_id = request.session;
        submission.requested_context.source_id = request.source;
        let result = l.submit_query(submission, c)?;
        let history = result.history_save.clone();
        Ok(json!({"result": value(result)?, "history_save": history}))
    })
    .await;
    // Keep the CLI envelope: history_save sits beside data.
    match result {
        Ok(mut both) => {
            let history = both["history_save"].take();
            let mut response = json!({"api_version":1,"ok":true,"data":both["result"].take()});
            if !history.is_null() {
                response["history_save"] = history;
            }
            Json(response).into_response()
        }
        Err(error) => envelope(Err(error)),
    }
}

#[derive(Deserialize)]
struct HistoryQuery {
    #[serde(default)]
    text: String,
    outcome: Option<String>,
    robot: Option<String>,
    session: Option<String>,
    source: Option<String>,
    before: Option<String>,
    limit: Option<usize>,
}

async fn history_search(
    State(state): State<Arc<AppState>>,
    Query(q): Query<HistoryQuery>,
) -> Response {
    envelope(
        blocking(&state, QUERY_TIMEOUT, move |l, c| {
            l.history_search(
                &Search {
                    text: q.text,
                    outcome: q.outcome,
                    robot_id: q.robot,
                    session_id: q.session,
                    source_id: q.source,
                    before: q.before,
                    limit: q.limit.unwrap_or(20),
                },
                c,
            )
        })
        .await,
    )
}

async fn history_get(State(state): State<Arc<AppState>>, Path(id): Path<String>) -> Response {
    envelope(blocking(&state, QUERY_TIMEOUT, move |l, c| l.history_get(&id, c)).await)
}

#[derive(Deserialize)]
struct KnowledgeQuery {
    #[serde(default)]
    text: String,
    robot: Option<String>,
    season: Option<i32>,
    #[serde(default)]
    all: bool,
    limit: Option<usize>,
}

async fn knowledge_search(
    State(state): State<Arc<AppState>>,
    Query(q): Query<KnowledgeQuery>,
) -> Response {
    envelope(
        blocking(&state, QUERY_TIMEOUT, move |l, c| {
            l.knowledge_search(
                &q.text,
                q.robot.as_deref(),
                q.season,
                q.all,
                q.limit.unwrap_or(20),
                c,
            )
        })
        .await,
    )
}

async fn knowledge_get(State(state): State<Arc<AppState>>, Path(id): Path<String>) -> Response {
    envelope(blocking(&state, QUERY_TIMEOUT, move |l, c| l.knowledge_get(&id, c)).await)
}

async fn knowledge_operation(
    State(state): State<Arc<AppState>>,
    Path(id): Path<String>,
) -> Response {
    envelope(
        blocking(&state, QUERY_TIMEOUT, move |l, c| {
            l.knowledge_operation(&id, c)
        })
        .await,
    )
}

async fn knowledge_save(
    State(state): State<Arc<AppState>>,
    Json(request): Json<SaveRequest>,
) -> Response {
    envelope(
        blocking(&state, QUERY_TIMEOUT, move |l, c| {
            l.knowledge_save(&request, c)
        })
        .await,
    )
}

fn valid_digest(digest: &str) -> bool {
    digest.len() == 64
        && digest
            .bytes()
            .all(|b| matches!(b, b'0'..=b'9' | b'a'..=b'f'))
}

/// Store an original log by its SHA-256, verifying the content on the way in.
async fn upload(
    State(state): State<Arc<AppState>>,
    Path(digest): Path<String>,
    body: Body,
) -> Response {
    envelope(store_upload(&state, &digest, body).await)
}

async fn store_upload(state: &AppState, digest: &str, body: Body) -> Result<Value> {
    if !valid_digest(digest) {
        return Err(Error::new(
            "invalid_arguments",
            "Name the upload by its lowercase SHA-256",
        ));
    }
    let target = state.work.join("uploads").join(digest);
    if target.is_file() {
        return Ok(json!({"status":"present","sha256":digest}));
    }
    let partial = state
        .work
        .join("uploads")
        .join(format!("{digest}.{}.part", uuid::Uuid::new_v4().simple()));
    let mut file = tokio::fs::File::create(&partial).await?;
    let mut hash = Sha256::new();
    let mut length = 0u64;
    let mut stream = body.into_data_stream();
    let written = async {
        while let Some(chunk) = stream.next().await {
            let chunk = chunk.map_err(|e| Error::new("io", e))?;
            length += chunk.len() as u64;
            if length > MAX_ORIGINAL_BYTES {
                return Err(Error::new(
                    "invalid_arguments",
                    "Original logs are limited to 4 GiB",
                ));
            }
            hash.update(&chunk);
            file.write_all(&chunk).await?;
        }
        file.sync_all().await?;
        Ok(())
    }
    .await;
    drop(file);
    let finished = written.and_then(|()| {
        if format!("{:x}", hash.finalize()) == digest {
            Ok(())
        } else {
            Err(Error::new(
                "invalid_arguments",
                "The upload doesn't match its SHA-256",
            ))
        }
    });
    if let Err(error) = finished {
        let _ = tokio::fs::remove_file(&partial).await;
        return Err(error);
    }
    if tokio::fs::rename(&partial, &target).await.is_err() {
        // Another upload of the same content finished first.
        let _ = tokio::fs::remove_file(&partial).await;
        if !target.is_file() {
            return Err(Error::new("io", "Could not store the upload"));
        }
    }
    Ok(json!({"status":"stored","sha256":digest,"byte_length":length}))
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct PushedOperation {
    operation_id: String,
    operation: Operation,
}
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Push {
    operations: Vec<PushedOperation>,
}
#[derive(Serialize)]
struct PushResult {
    operation_id: String,
    #[serde(flatten)]
    outcome: OperationOutcome,
}

/// Replay pushed edits in order. A transient failure stops the batch; the edits
/// after it are not attempted and can be pushed again.
async fn operations(State(state): State<Arc<AppState>>, Json(push): Json<Push>) -> Response {
    let uploads = state.work.join("uploads");
    envelope(
        blocking(&state, WRITE_TIMEOUT, move |l, c| {
            let mut results = Vec::new();
            for pushed in push.operations {
                let original = match &pushed.operation {
                    Operation::Import(import) if valid_digest(&import.sha256) => {
                        Some(uploads.join(&import.sha256)).filter(|p| p.is_file())
                    }
                    _ => None,
                };
                let outcome = match l.apply_operation(
                    &pushed.operation_id,
                    &pushed.operation,
                    original.as_deref(),
                    c,
                ) {
                    Ok(outcome) => outcome,
                    Err(error) => return Ok(json!({"results": results, "stopped": error})),
                };
                if let Some(original) = original {
                    let _ = std::fs::remove_file(original);
                }
                results.push(PushResult {
                    operation_id: pushed.operation_id,
                    outcome,
                });
            }
            Ok(json!({ "results": results }))
        })
        .await,
    )
}

#[derive(Deserialize)]
struct ChangesQuery {
    after: Option<i64>,
}

async fn changes(State(state): State<Arc<AppState>>, Query(q): Query<ChangesQuery>) -> Response {
    let root = state.work.join("changes");
    envelope(
        blocking(&state, WRITE_TIMEOUT, move |l, c| {
            remove_expired(&root);
            let id = uuid::Uuid::new_v4().simple().to_string();
            let set = l.export_changes(q.after, &root.join(&id), c)?;
            Ok(json!({"change_id": id, "change_set": set}))
        })
        .await,
    )
}

fn remove_expired(root: &std::path::Path) {
    let Ok(entries) = std::fs::read_dir(root) else {
        return;
    };
    for entry in entries.flatten() {
        let expired = entry
            .metadata()
            .and_then(|m| m.modified())
            .ok()
            .and_then(|t| t.elapsed().ok())
            .is_some_and(|age| age > CHANGE_SET_TTL);
        if expired {
            let _ = std::fs::remove_dir_all(entry.path());
        }
    }
}

async fn change_file(
    State(state): State<Arc<AppState>>,
    Path((id, path)): Path<(String, String)>,
) -> Response {
    let safe = id.len() == 32
        && id.bytes().all(|b| b.is_ascii_hexdigit())
        && path.split('/').all(|part| {
            !part.is_empty() && part != "." && part != ".." && !part.contains(['\\', ':'])
        });
    let not_found = || {
        envelope(Err(Error::new(
            "not_found",
            "This change set has expired. Pull again",
        )))
    };
    if !safe {
        return not_found();
    }
    let file = state.work.join("changes").join(id).join(path);
    match tokio::fs::File::open(&file).await {
        Ok(file) => {
            let body = Body::from_stream(tokio_util::io::ReaderStream::new(file));
            ([(header::CONTENT_TYPE, "application/octet-stream")], body).into_response()
        }
        Err(_) => not_found(),
    }
}
