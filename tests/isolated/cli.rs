use crate::common;
use std::process::Command;

#[path = "../../src/cli.rs"]
#[allow(dead_code)]
mod cli_dispatch;

#[test]
fn cli_bounds_sql_input_and_waits_cancellably() {
    let _alone = crate::alone();
    use std::{
        io::Write,
        process::Stdio,
        time::{Duration, Instant},
    };
    let dir = tempfile::tempdir().unwrap();
    let command = || {
        let mut command = Command::new(env!("CARGO_BIN_EXE_hawk-scope"));
        command.arg("--library").arg(dir.path());
        command
    };
    let mut child = command()
        .args(["--timeout-seconds", "1", "query"])
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .spawn()
        .unwrap();
    let open_pipe = child.stdin.take().unwrap();
    let started = Instant::now();
    loop {
        if child.try_wait().unwrap().is_some() {
            break;
        }
        if started.elapsed() > Duration::from_secs(8) {
            let _ = child.kill();
            panic!("Open stdin ignored the operation deadline");
        }
        std::thread::sleep(Duration::from_millis(10));
    }
    let output = child.wait_with_output().unwrap();
    drop(open_pipe);
    assert_eq!(
        serde_json::from_slice::<serde_json::Value>(&output.stdout).unwrap()["error"]["code"],
        "timeout"
    );
    let oversized = vec![b' '; 1024 * 1024 + 1];
    let sql_file = dir.path().join("oversized.sql");
    std::fs::write(&sql_file, &oversized).unwrap();
    let output = command()
        .args(["query", "--file"])
        .arg(&sql_file)
        .output()
        .unwrap();
    assert_eq!(
        serde_json::from_slice::<serde_json::Value>(&output.stdout).unwrap()["error"]["code"],
        "invalid_sql"
    );
    let mut child = command()
        .arg("query")
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .spawn()
        .unwrap();
    let mut input = child.stdin.take().unwrap();
    input.write_all(&oversized).unwrap();
    // Keep the producer open: the overflow sentinel suffices without EOF.
    let started = Instant::now();
    loop {
        if child.try_wait().unwrap().is_some() {
            break;
        }
        if started.elapsed() > Duration::from_secs(8) {
            let _ = child.kill();
            panic!("Oversized stdin waited for EOF");
        }
        std::thread::sleep(Duration::from_millis(10));
    }
    let output = child.wait_with_output().unwrap();
    drop(input);
    assert_eq!(
        serde_json::from_slice::<serde_json::Value>(&output.stdout).unwrap()["error"]["code"],
        "invalid_sql"
    );
    let output = command()
        .args([
            "--timeout-seconds",
            "18446744073709551615",
            "query",
            "--sql",
            "SELECT 1",
        ])
        .output()
        .unwrap();
    assert_eq!(output.status.code(), Some(2));
    assert_eq!(
        serde_json::from_slice::<serde_json::Value>(&output.stdout).unwrap()["error"]["code"],
        "invalid_arguments"
    );
}

#[test]
fn dispatched_cli_query_retains_starting_interpretation_and_cancel_identity() {
    let _alone = crate::alone();
    use common::{interpretation_fixture::control, query_consistency_fixture::Fixture};
    use std::{sync::mpsc, thread, time::Duration};
    let (dir, lib, robot) = common::setup();
    let mut fixture = Fixture::new(&lib, dir.path(), &robot);
    let args = || {
        vec![
            "hawk-scope".into(),
            "--library".into(),
            dir.path().to_string_lossy().into_owned(),
            "query".into(),
            "--sql".into(),
            fixture.sql(),
        ]
    };
    let arguments = args();
    let (pinned, ready) = mpsc::channel();
    let (release, resume) = mpsc::channel();
    let worker = thread::spawn(move || {
        cli_dispatch::dispatch_for_test(arguments, control(), move |library, sql, limits, c| {
            let snapshot = library.snapshot(c)?;
            pinned.send(snapshot.snapshot_id.clone()).unwrap();
            loop {
                c.check()?;
                match resume.recv_timeout(Duration::from_millis(10)) {
                    Ok(()) => break,
                    Err(mpsc::RecvTimeoutError::Timeout) => {}
                    Err(error) => panic!("{error}"),
                }
            }
            snapshot.execute(sql, limits, c)
        })
    });
    let snapshot = ready.recv_timeout(Duration::from_secs(30)).unwrap();
    fixture.publish(&lib);
    release.send(()).unwrap();
    let (old, code) = worker.join().unwrap();
    assert_eq!(code, 0);
    assert_eq!(old["api_version"], 1);
    assert_eq!(old["ok"], true);
    assert_eq!(old["data"]["snapshot_id"], snapshot);
    assert_eq!(
        old["data"]["rows"],
        serde_json::json!(fixture.expected(false))
    );
    // Subsequent query uses the actual executable, with a process deadline too.
    let started = std::time::Instant::now();
    let mut child = Command::new(env!("CARGO_BIN_EXE_hawk-scope"))
        .arg("--library")
        .arg(dir.path())
        .args(["--timeout-seconds", "30", "query", "--sql", &fixture.sql()])
        .stdout(std::process::Stdio::piped())
        .spawn()
        .unwrap();
    while child.try_wait().unwrap().is_none() {
        if started.elapsed() > Duration::from_secs(30) {
            let _ = child.kill();
            let _ = child.wait();
            panic!("CLI query exceeded 30 seconds");
        }
        thread::sleep(Duration::from_millis(10));
    }
    let output = child.wait_with_output().unwrap();
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stdout)
    );
    let new: serde_json::Value = serde_json::from_slice(&output.stdout).unwrap();
    assert_eq!(
        new["data"]["rows"],
        serde_json::json!(fixture.expected(true))
    );
    assert_ne!(old["data"]["snapshot_id"], new["data"]["snapshot_id"]);
    assert_ne!(old["data"]["run_id"], new["data"]["run_id"]);
    let arguments = vec![
        "hawk-scope".into(),
        "--library".into(),
        dir.path().to_string_lossy().into_owned(),
        "query".into(),
        "--sql".into(),
        fixture.sql(),
    ];
    let cancelled = control();
    let worker_control = cancelled.clone();
    let (pinned, ready) = mpsc::channel();
    let (done, result) = mpsc::channel();
    let worker = thread::spawn(move || {
        done.send(cli_dispatch::dispatch_for_test(
            arguments,
            worker_control,
            move |library, _, _, c| {
                let _snapshot = library.snapshot(c)?;
                pinned.send(()).unwrap();
                loop {
                    c.check()?;
                    thread::sleep(Duration::from_millis(10));
                }
            },
        ))
        .unwrap();
    });
    ready.recv_timeout(Duration::from_secs(30)).unwrap();
    cancelled.cancel();
    let (error, code) = result.recv_timeout(Duration::from_secs(2)).unwrap();
    worker.join().unwrap();
    assert_eq!(code, 130);
    assert_eq!(error["api_version"], 1);
    assert_eq!(error["ok"], false);
    assert_eq!(error["error"]["code"], "cancelled");
    let _exclusive =
        hawk_scope::core::locking::Lock::acquire(dir.path(), "lifecycle.lock", true, &control())
            .unwrap();
}

#[test]
fn history_cli_live_process_is_not_interrupted_and_killed_owner_recovers_unknown() {
    let _alone = crate::alone();
    use hawk_scope::core::{Control, Library, history::Search};
    use std::{
        process::Stdio,
        time::{Duration, Instant},
    };
    struct Child(std::process::Child);
    impl Drop for Child {
        fn drop(&mut self) {
            let _ = self.0.kill();
            let _ = self.0.wait();
        }
    }
    let dir = tempfile::tempdir().unwrap();
    let library = Library::open(dir.path()).unwrap();
    library.initialize(&Control::default()).unwrap();
    let sql = "SELECT sum(i * 0.123456789) FROM range(1000000000000) t(i)";
    let mut child = Child(
        Command::new(env!("CARGO_BIN_EXE_hawk-scope"))
            .arg("--library")
            .arg(dir.path())
            .args(["--timeout-seconds", "120", "query", "--sql", sql])
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .spawn()
            .unwrap(),
    );
    let deadline = Instant::now() + Duration::from_secs(30);
    let record = loop {
        assert!(
            Instant::now() < deadline,
            "Child never reached running history"
        );
        assert!(
            child.0.try_wait().unwrap().is_none(),
            "Child exited before recovery check"
        );
        let page = library
            .history_search(
                &Search {
                    outcome: Some("running".into()),
                    limit: 10,
                    ..Default::default()
                },
                &Control::default(),
            )
            .unwrap();
        if let Some(record) = page.records.into_iter().next() {
            break record;
        }
        std::thread::sleep(Duration::from_millis(30));
    };
    assert_eq!(library.history_recover(&Control::default()).unwrap(), 0);
    assert_eq!(
        library
            .history_get(&record.id, &Control::default())
            .unwrap()
            .outcome,
        "running"
    );
    child.0.kill().unwrap();
    child.0.wait().unwrap();
    assert_eq!(library.history_recover(&Control::default()).unwrap(), 1);
    let recovered = library
        .history_get(&record.id, &Control::default())
        .unwrap();
    assert_eq!(recovered.sql, sql);
    assert_eq!(recovered.outcome, "interrupted");
    assert_eq!(recovered.snapshot_id, record.snapshot_id);
    assert!(recovered.ended_ms.is_none());
    assert_eq!(recovered.error.unwrap().code, "outcome_unknown");
}

#[test]
fn history_cli_cancelled_submission_keeps_exit_and_inspectable_identity() {
    let _alone = crate::alone();
    use hawk_scope::core::{
        Control, Library,
        history::{Search, Submission},
    };
    let dir = tempfile::tempdir().unwrap();
    let library = Library::open(dir.path()).unwrap();
    library.initialize(&Control::default()).unwrap();
    let c = Control::default();
    c.cancel();
    let (envelope, code) = cli_dispatch::dispatch_for_test(
        vec![
            "hawk-scope".into(),
            "--library".into(),
            dir.path().to_string_lossy().into_owned(),
            "query".into(),
            "--sql".into(),
            "SELECT 'cancelled before snapshot'".into(),
        ],
        c,
        |library, sql, limits, c| {
            library.submit_query(Submission::new(sql.into(), "cli", limits), c)
        },
    );
    assert_eq!(code, 130);
    assert_eq!(envelope["error"]["code"], "cancelled");
    let id = envelope["error"]["details"]["run_id"].as_str().unwrap();
    let record = library.history_get(id, &Control::default()).unwrap();
    assert_eq!(record.outcome, "cancelled");
    assert!(record.snapshot_id.is_none());
    assert_eq!(record.sql, "SELECT 'cancelled before snapshot'");
    assert_eq!(
        library
            .history_search(
                &Search {
                    limit: 20,
                    ..Default::default()
                },
                &Control::default()
            )
            .unwrap()
            .records
            .len(),
        1
    );
}
