mod common;
use common::{interpretation_fixture as fixture, query_consistency_fixture::Fixture};
use hawk_scope::core::Library;
use serde_json::{Value, json};
use sha2::{Digest, Sha256};
use std::{
    collections::BTreeMap,
    io::{BufRead, BufReader, Write},
    path::{Path, PathBuf},
    process::{Child, ChildStdin, Command, Stdio},
    sync::mpsc,
    time::{Duration, Instant},
};

struct Native {
    child: Child,
    input: Option<ChildStdin>,
    output: mpsc::Receiver<String>,
}
impl Native {
    fn new(root: &Path) -> Self {
        let mut child = Command::new("python")
            .args([
                "scripts/probe_external_raw.py",
                "--session",
                root.to_str().unwrap(),
            ])
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::inherit())
            .spawn()
            .unwrap();
        let input = child.stdin.take();
        let output = child.stdout.take().unwrap();
        let (tx, rx) = mpsc::channel();
        std::thread::spawn(move || {
            for line in BufReader::new(output).lines() {
                if tx.send(line.unwrap()).is_err() {
                    break;
                }
            }
        });
        Self {
            child,
            input,
            output: rx,
        }
    }
    fn request(&mut self, command: Value) -> Value {
        let input = self.input.as_mut().unwrap();
        writeln!(input, "{command}").unwrap();
        input.flush().unwrap();
        let line = self
            .output
            .recv_timeout(Duration::from_secs(60))
            .expect("native response deadline");
        serde_json::from_str(&line).unwrap()
    }
    fn sql(&mut self, sql: &str) -> Value {
        self.request(json!(sql))
    }
    fn close(&mut self) {
        self.input.take();
        let deadline = Instant::now() + Duration::from_secs(10);
        loop {
            if let Some(status) = self.child.try_wait().unwrap() {
                assert!(status.success());
                return;
            }
            assert!(Instant::now() < deadline, "native close deadline");
            std::thread::sleep(Duration::from_millis(10));
        }
    }
}
impl Drop for Native {
    fn drop(&mut self) {
        let _ = self.child.kill();
        let _ = self.child.wait();
    }
}
fn encoded(value: Value) -> Value {
    match value {
        Value::Number(n) => json!(n.to_string()),
        Value::Array(a) => Value::Array(a.into_iter().map(encoded).collect()),
        v => v,
    }
}
fn files(root: &Path) -> BTreeMap<PathBuf, (u64, String)> {
    let mut result = BTreeMap::new();
    let mut pending = vec![root.to_owned()];
    while let Some(path) = pending.pop() {
        for entry in std::fs::read_dir(path).unwrap() {
            let path = entry.unwrap().path();
            if path.is_dir() {
                pending.push(path);
            } else {
                let bytes = std::fs::read(&path).unwrap();
                result.insert(
                    path,
                    (bytes.len() as u64, format!("{:x}", Sha256::digest(bytes))),
                );
            }
        }
    }
    result
}
pub fn fixture_connection(root: &std::path::Path) -> duckdb::Connection {
    let config = duckdb::Config::default()
        .allow_unsigned_extensions()
        .unwrap();
    let conn = duckdb::Connection::open_in_memory_with_flags(config).unwrap();
    conn.execute_batch("SET autoinstall_known_extensions=false; SET autoload_known_extensions=false; SET checkpoint_on_detach=DISABLED; PRAGMA disable_checkpoint_on_shutdown;").unwrap();
    let platform = if cfg!(windows) {
        "windows_amd64"
    } else if cfg!(target_os = "macos") {
        "osx_arm64"
    } else {
        "linux_amd64"
    };
    let runtime = std::env::var_os("HAWK_SCOPE_RUNTIME")
        .map(std::path::PathBuf::from)
        .unwrap_or_else(|| {
            std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR"))
                .join("runtime")
                .join(platform)
        });
    let quote = |p: &std::path::Path| {
        format!(
            "'{}'",
            p.to_string_lossy().replace('\\', "/").replace('\'', "''")
        )
    };
    for extension in ["sqlite_scanner", "ducklake"] {
        conn.execute_batch(&format!(
            "LOAD {}",
            quote(&runtime.join(format!("{extension}.duckdb_extension")))
        ))
        .unwrap();
    }
    let catalog = root
        .join("catalog.sqlite")
        .to_string_lossy()
        .replace('\\', "/")
        .replace('\'', "''");
    conn.execute_batch(&format!("ATTACH 'ducklake:sqlite:{catalog}' AS lake (DATA_PATH {}, AUTOMATIC_MIGRATION false); USE lake;", quote(&root.join("data")))).unwrap();
    conn
}

#[test]
fn held_native_reader_survives_publication_and_maintenance() {
    let dir = tempfile::tempdir().unwrap();
    let library = Library::open(dir.path().join("library")).unwrap();
    let robot = library
        .create_robot("Robot", 2026, None, &fixture::control())
        .unwrap();
    let mut f = Fixture::new(&library, dir.path(), &robot);
    fixture_connection(&library.root)
        .execute_batch("CALL ducklake_flush_inlined_data('lake')")
        .unwrap();
    let before_files = files(&library.root.join("data"));
    assert!(!before_files.is_empty());
    assert!(before_files.values().all(|(bytes, _)| *bytes > 0));
    let mut reader = Native::new(&library.root);
    reader.sql("BEGIN");
    reader.sql(&format!(
        "PREPARE held AS {}",
        f.sql().replace("memory.", "external_reader.")
    ));
    let definitions_sql = "SELECT schema_name,view_name,sql FROM duckdb_views() WHERE database_name='external_reader' ORDER BY schema_name,view_name";
    let definitions = reader.sql(definitions_sql);
    assert_eq!(
        encoded(reader.sql("EXECUTE held")),
        json!(f.expected(false))
    );
    f.publish(&library);
    library
        .update_practice(&robot, &f.session, "Changed", &[], &fixture::control())
        .unwrap();
    library
        .set_query_name("robot", &robot, 1, "renamed", &fixture::control())
        .unwrap();
    library
        .regenerate(&f.sources[0], &fixture::control())
        .unwrap();
    let retained = files(&library.root.join("data"));
    let report = library.maintain(&fixture::control()).unwrap();
    assert_eq!(report.expired_snapshots, 0);
    assert_eq!(report.removed_derived_files, 0);
    assert_eq!(report.retained_derived_files, retained.len() as u64);
    assert_eq!(
        report.retained_derived_bytes,
        retained.values().map(|v| v.0).sum::<u64>()
    );
    assert_eq!(files(&library.root.join("data")), retained);
    for (path, hash) in before_files {
        assert_eq!(retained.get(&path), Some(&hash));
    }
    assert_eq!(reader.sql(definitions_sql), definitions);
    assert_eq!(
        encoded(reader.sql("EXECUTE held")),
        json!(f.expected(false))
    );
    reader.sql("COMMIT");
    reader.sql("BEGIN");
    assert_eq!(encoded(reader.sql("EXECUTE held")), json!(f.expected(true)));
    assert_eq!(
        reader.sql("SELECT DISTINCT session_name FROM signals.renamed"),
        json!([["Changed"]])
    );
    reader.sql("ROLLBACK");
    reader.close();
    let mut fresh = Native::new(&library.root);
    assert_eq!(
        encoded(fresh.sql(&f.sql().replace("memory.", "external_reader."))),
        json!(f.expected(true))
    );
    fresh.close();
    f.assert_rejected_writes(&library);
    library
        .create_robot("After", 2026, None, &fixture::control())
        .unwrap();
}

#[test]
fn native_interrupt_requires_explicit_rollback_and_disconnect_releases_resources() {
    let dir = tempfile::tempdir().unwrap();
    let library = Library::open(dir.path().join("library")).unwrap();
    library
        .create_robot("Robot", 2026, None, &fixture::control())
        .unwrap();
    let mut reader = Native::new(&library.root);
    reader.sql("BEGIN");
    assert_eq!(
        reader.sql("SELECT count(*) FROM catalog.robots"),
        json!([[1]])
    );
    assert_eq!(
        reader.request(json!({"action":"interrupt"})),
        json!({"interrupted":true,"rollback_performed":false})
    );
    reader.sql("ROLLBACK");
    assert_eq!(reader.sql("SELECT 42"), json!([[42]]));
    reader.sql("BEGIN");
    reader.sql("SELECT * FROM catalog.robots");
    reader.close(); // Connection close releases an uncommitted transaction too.
    library
        .create_robot("After", 2026, None, &fixture::control())
        .unwrap();
    let mut fresh = Native::new(&library.root);
    assert_eq!(
        fresh.sql("SELECT count(*) FROM catalog.robots"),
        json!([[2]])
    );
    fresh.close();
}
