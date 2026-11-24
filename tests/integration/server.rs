use crate::common::interpretation_fixture as fixture;
use crate::sync::{note, observable};
use hawk_scope::{
    core::{Library, import::ImportDestination},
    remote::Remote,
    server::{RunningServer, ServerOptions},
};
use serde_json::{Value, json};

fn serve(dir: &std::path::Path, shared: &Library) -> (RunningServer, String) {
    let token = shared
        .create_token("Test analyst", &fixture::control())
        .unwrap()
        .secret;
    let server = hawk_scope::server::start(ServerOptions {
        library: shared.root.clone(),
        listen: "127.0.0.1:0".parse().unwrap(),
        work: dir.join("server-work"),
        query_slots: 1,
    })
    .unwrap();
    (server, token)
}

fn call(method: &str, url: &str, token: Option<&str>, body: Option<Value>) -> (u16, Value) {
    let agent: ureq::Agent = ureq::Agent::config_builder()
        .http_status_as_error(false)
        .build()
        .into();
    let request = match method {
        "GET" => agent.get(url).force_send_body(),
        _ => agent.post(url),
    };
    let request = match token {
        Some(token) => request.header("Authorization", &format!("Bearer {token}")),
        None => request,
    };
    let mut response = match body {
        Some(body) => request.send_json(body),
        None => request.send_empty(),
    }
    .unwrap();
    (
        response.status().as_u16(),
        response.body_mut().read_json().unwrap(),
    )
}

#[test]
fn copies_join_push_and_pull_over_http_and_agents_query_with_a_token() {
    let dir = tempfile::tempdir().unwrap();
    let shared = Library::open(dir.path().join("shared")).unwrap();
    let robot = shared
        .create_robot("Test", 2026, Some(2713), &fixture::control())
        .unwrap();
    fixture::session_a(&dir.path().join("a.wpilog"));
    fixture::import(
        &shared,
        &dir.path().join("a.wpilog"),
        &robot,
        ImportDestination::CreateSession {
            label: "Practice A".into(),
        },
    );
    let (server, token) = serve(dir.path(), &shared);
    let base = format!("http://{}", server.address);

    // No token, a wrong token: refused before any library work.
    let (status, body) = call("GET", &format!("{base}/v1/status"), None, None);
    assert_eq!(
        (status, body["error"]["code"].clone()),
        (401, json!("unauthorized"))
    );
    let (status, _) = call("GET", &format!("{base}/v1/status"), Some("hst_wrong"), None);
    assert_eq!(status, 401);

    // A copy joins, works offline, and syncs.
    let remote = Remote::new(&base, &token);
    let copy = Library::open(dir.path().join("copy")).unwrap();
    remote.create_copy(&copy, &fixture::control()).unwrap();
    assert_eq!(observable(&shared), observable(&copy));
    fixture::session_b(&dir.path().join("b.wpilog"));
    fixture::import(
        &copy,
        &dir.path().join("b.wpilog"),
        &robot,
        ImportDestination::CreateSession {
            label: "Practice B".into(),
        },
    );
    copy.knowledge_save(&note(&robot, "The battery sags"), &fixture::control())
        .unwrap();
    let outcome = remote.sync(&copy, &fixture::control()).unwrap();
    assert_eq!(
        (
            outcome.push.applied,
            outcome.push.conflicts,
            outcome.push.rejected
        ),
        (2, 0, 0)
    );
    assert_eq!(observable(&shared), observable(&copy));

    // An agent with no local install queries the shared library.
    let (status, names) = call(
        "GET",
        &format!("{base}/v1/names?robot={robot}"),
        Some(&token),
        None,
    );
    assert_eq!(status, 200);
    let relation = names["data"]["analytical_relations"][0]["relation"]
        .as_str()
        .unwrap()
        .to_owned();
    let (status, result) = call(
        "POST",
        &format!("{base}/v1/query"),
        Some(&token),
        Some(json!({"sql": format!("SELECT count(*) AS n FROM {relation}"), "max_rows": 10})),
    );
    assert_eq!(status, 200, "{result}");
    assert_eq!(result["ok"], json!(true));
    assert!(result["data"]["run_id"].is_string());
    assert!(result["history_save"]["saved"].as_bool().unwrap());
    let (status, refused) = call(
        "POST",
        &format!("{base}/v1/query"),
        Some(&token),
        Some(json!({"sql": "DELETE FROM catalog.robots"})),
    );
    assert_eq!(status, 400);
    assert_eq!(refused["error"]["code"], json!("read_only_violation"));

    // A revoked token stops working once its cache entry expires; a new server
    // checks the catalog straight away.
    let id = shared.tokens(&fixture::control()).unwrap()[0].id.clone();
    shared.revoke_token(&id, &fixture::control()).unwrap();
    server.stop().unwrap();
    let server = hawk_scope::server::start(ServerOptions {
        library: shared.root.clone(),
        listen: "127.0.0.1:0".parse().unwrap(),
        work: dir.path().join("server-work"),
        query_slots: 1,
    })
    .unwrap();
    let (status, _) = call(
        "GET",
        &format!("http://{}/v1/status", server.address),
        Some(&token),
        None,
    );
    assert_eq!(status, 401);
    server.stop().unwrap();
}
