//! Kill the real importer at publication boundaries, then retry in a fresh process.
use hawk_scope::core::{
    Control, Library,
    import::{ImportOptions, ImportPhase},
    query::Limits,
};
use std::{
    path::PathBuf,
    process::{Child, Command, Stdio},
    time::{Duration, Instant},
};

use crate::common::throughput_fixture;

struct KillOnDrop(Child);
impl Drop for KillOnDrop {
    fn drop(&mut self) {
        let _ = self.0.kill();
        let _ = self.0.wait();
    }
}

#[test]
fn recovery_child() {
    let _alone = crate::alone();
    let Some(root) = std::env::var_os("HAWK_TEST_WRITER_ROOT") else {
        return;
    };
    let root = PathBuf::from(root);
    let robot = std::env::var("HAWK_TEST_WRITER_ROBOT").unwrap();
    let stop = std::env::var("HAWK_TEST_WRITER_STOP").unwrap();
    let library = Library::open(&root).unwrap();
    let result = library.import_batch_with_progress(
        &[root.join("input.wpilog")],
        &robot,
        ImportOptions::default(),
        &Control::new(Duration::from_secs(90)),
        |_, phase| {
            let selected = match stop.as_str() {
                "before_write" => phase == ImportPhase::Writing,
                "mid_batch" => matches!(phase, ImportPhase::WritingRows { completed, total } if completed >= 8192 && completed < total),
                "during_flush" => phase == ImportPhase::Flushing,
                "before_commit" => phase == ImportPhase::BeforeCommit,
                "after_commit" => phase == ImportPhase::Completed,
                _ => panic!("unknown recovery phase"),
            };
            if selected {
                std::fs::write(root.join("at-boundary"), format!("{phase:?}")).unwrap();
                loop {
                    std::thread::park_timeout(Duration::from_secs(1));
                }
            }
            Ok(())
        },
    );
    panic!("Importer missed requested boundary: {result:?}");
}

fn count(library: &Library, sql: &str) -> u64 {
    library
        .query(sql, Limits::default(), &Control::default())
        .unwrap()
        .rows[0][0]
        .as_str()
        .unwrap()
        .parse()
        .unwrap()
}

#[test]
fn killed_writer_retries_exactly_once_and_preserves_held_snapshot() {
    let _alone = crate::alone();
    for phase in [
        "before_write",
        "mid_batch",
        "during_flush",
        "before_commit",
        "after_commit",
    ] {
        let directory = tempfile::tempdir().unwrap();
        let root = directory.path();
        let library = Library::open(root).unwrap();
        let robot = library
            .create_robot("Recovery", 2026, None, &Control::default())
            .unwrap();
        let input = root.join("input.wpilog");
        throughput_fixture::throughput_fixture(&input, 7, 1, 20_000);
        let bytes = std::fs::read(&input).unwrap();
        let expected = wpilog_polars::datalog::DataLogReader::new(&bytes)
            .records()
            .unwrap()
            .map(Result::unwrap)
            .filter(|record| !record.is_control())
            .count() as u64;
        let held = library.snapshot(&Control::default()).unwrap();
        let error_log = std::fs::File::create(root.join("worker.stderr")).unwrap();
        let mut child = KillOnDrop(
            Command::new(std::env::current_exe().unwrap())
                .args(["--exact", "writer_recovery::recovery_child", "--nocapture"])
                .env("HAWK_TEST_WRITER_ROOT", root)
                .env("HAWK_TEST_WRITER_ROBOT", &robot)
                .env("HAWK_TEST_WRITER_STOP", phase)
                .stdout(Stdio::null())
                .stderr(error_log)
                .spawn()
                .unwrap(),
        );
        let started = Instant::now();
        while !root.join("at-boundary").exists() {
            if let Some(exit) = child.0.try_wait().unwrap() {
                panic!(
                    "{phase}: child exited {exit}; {}",
                    std::fs::read_to_string(root.join("worker.stderr")).unwrap()
                );
            }
            assert!(
                started.elapsed() < Duration::from_secs(20),
                "{phase}: boundary timeout"
            );
            std::thread::sleep(Duration::from_millis(20));
        }
        child.0.kill().unwrap();
        child.0.wait().unwrap();
        let published = u64::from(phase == "after_commit");
        assert_eq!(
            count(&library, "SELECT count(*) FROM catalog.sources"),
            published,
            "{phase}"
        );
        assert_eq!(
            held.execute(
                "SELECT count(*) FROM catalog.sources",
                Limits::default(),
                &Control::default()
            )
            .unwrap()
            .rows[0][0]
                .as_str(),
            Some("0"),
            "{phase}: held snapshot changed"
        );
        let outcome = library.import(&input, &robot, &Control::default()).unwrap();
        assert_eq!(
            outcome.status,
            if published == 1 {
                "duplicate_skipped"
            } else {
                "imported"
            },
            "{phase}"
        );
        assert_eq!(
            count(&library, "SELECT count(*) FROM catalog.sources"),
            1,
            "{phase}"
        );
        assert_eq!(
            count(
                &library,
                &format!("SELECT count(*) FROM lake.raw.robot_{robot}")
            ),
            expected,
            "{phase}"
        );
        assert_eq!(
            held.execute(
                &format!("SELECT count(*) FROM lake.raw.robot_{robot}"),
                Limits::default(),
                &Control::default()
            )
            .unwrap()
            .rows[0][0]
                .as_str(),
            Some("0"),
            "{phase}: retry changed held snapshot"
        );
    }
}
