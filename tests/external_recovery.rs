mod common;
use common::interpretation_fixture as fixture;
use hawk_scope::core::{
    Control, Error, Library, import::ImportDestination, recovery::RecoveryPhase,
};
use serde_json::{Value, json};
use std::{
    io::Write,
    path::Path,
    process::{Command, Stdio},
};

fn external(root: &Path, alias: &str, sql: &str) -> Value {
    let mut process = Command::new("python")
        .args([
            "scripts/probe_external_raw.py",
            "--query",
            root.to_str().unwrap(),
            alias,
        ])
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .unwrap();
    process
        .stdin
        .take()
        .unwrap()
        .write_all(sql.as_bytes())
        .unwrap();
    let output = process.wait_with_output().unwrap();
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    serde_json::from_slice(&output.stdout).unwrap()
}

fn encoded(value: Value) -> Value {
    match value {
        Value::Number(n) => Value::String(n.to_string()),
        Value::Array(a) => Value::Array(a.into_iter().map(encoded).collect()),
        other => other,
    }
}

fn mutate(root: &Path, sql: &str) {
    let output = Command::new("python").args(["-c", "import sys; from pathlib import Path; sys.path.insert(0,'scripts'); import probe_external_raw as p; c=p.connect(); p.attach(c,Path(sys.argv[1]),'lake'); c.execute('USE lake'); c.execute(sys.argv[2]); c.close()", root.to_str().unwrap(), sql]).output().unwrap();
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
}
// Inspect deliberately unsupported fixtures without invoking the application's
// current-format probe. The only permitted read is the library identity row.
fn native_library_metadata(root: &Path) -> Value {
    let output = Command::new("python")
        .args([
            "-c",
            "import json,sys; from pathlib import Path; sys.path.insert(0,'scripts'); import probe_external_raw as p; c=p.connect(); p.attach(c,Path(sys.argv[1]),'lake',readonly=True); print(json.dumps(c.execute('SELECT id,schema_version,modified_sequence FROM lake.catalog.library').fetchall())); c.close()",
            root.to_str().unwrap(),
        ])
        .output()
        .unwrap();
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    serde_json::from_slice(&output.stdout).unwrap()
}

fn cli(root: &Path, action: &str) {
    let output = Command::new(env!("CARGO_BIN_EXE_hawk-scope"))
        .arg("--library")
        .arg(root)
        .arg(action)
        .output()
        .unwrap();
    assert!(
        output.status.success(),
        "{} {}",
        String::from_utf8_lossy(&output.stdout),
        String::from_utf8_lossy(&output.stderr)
    );
}

#[test]
fn native_repair_archive_and_managed_regeneration() {
    let dir = tempfile::tempdir().unwrap();
    let root = dir.path().join("library");
    let library = Library::open(&root).unwrap();
    let c = Control::new(std::time::Duration::from_secs(600));
    let robot = library.create_robot("Robot", 2026, None, &c).unwrap();
    let mut sources = Vec::new();
    for (name, write) in [
        ("A", fixture::session_a as fn(&Path)),
        ("B", fixture::session_b as fn(&Path)),
    ] {
        let input = dir.path().join(format!("{name}.wpilog"));
        write(&input);
        sources.push(fixture::import(
            &library,
            &input,
            &robot,
            ImportDestination::CreateSession { label: name.into() },
        ));
        std::fs::remove_file(input).unwrap();
    }
    let x = fixture::field(&library, &sources[0], "x")[2..].to_owned();
    library
        .create_signal(
            &robot,
            &hawk_scope::core::mappings::SignalInput {
                name: "speed".into(),
                aliases: vec!["old_speed".into()],
                field_ids: vec![x],
                assert_equivalent: true,
            },
            &c,
        )
        .unwrap();
    let analytical = fixture::comparison(&library, &robot, &sources);
    let raw = fixture::raw_comparison(&library, &robot, &sources);
    library
        .set_query_name("robot", &robot, 1, "renamed", &c)
        .unwrap();
    let identities = external(
        &root,
        "identity_reader",
        "SELECT * FROM catalog.name_bindings ORDER BY ALL",
    )["rows"]
        .clone();
    let origins = external(
        &root,
        "origin_reader",
        "SELECT * FROM signals.robot ORDER BY source_key,source_sequence",
    );
    mutate(&root, "DROP VIEW discovery.sources");
    let cancelled = Control::default();
    assert_eq!(
        library
            .repair_publication_with_progress(&cancelled, |phase| {
                if phase == RecoveryPhase::BeforeCommit {
                    cancelled.cancel();
                }
                Ok(())
            })
            .unwrap_err()
            .code,
        "cancelled"
    );
    cli(&root, "repair");
    cli(&root, "repair");
    for alias in ["reader_a", "reader_b"] {
        for (sql, expected) in [
            (&raw, fixture::raw_expected()),
            (&analytical, fixture::expected()),
        ] {
            assert_eq!(
                encoded(
                    external(&root, alias, &sql.replace("lake.", &format!("{alias}.")))["rows"]
                        .clone()
                ),
                json!(expected)
            );
        }
    }
    assert_eq!(
        external(
            &root,
            "identities_after",
            "SELECT * FROM catalog.name_bindings ORDER BY ALL"
        )["rows"],
        identities
    );
    mutate(
        &root,
        &format!(
            "DROP VIEW analytical.robot_{robot}; DROP VIEW discovery.sources; CREATE SCHEMA personal; CREATE VIEW personal.keep AS SELECT 42 AS value"
        ),
    );
    assert!(
        library
            .repair_publication_with_progress(&c, |phase| {
                if phase == RecoveryPhase::BeforeCommit {
                    Err(Error::new("injected", "before commit"))
                } else {
                    Ok(())
                }
            })
            .is_err()
    );
    cli(&root, "repair");
    cli(&root, "repair");
    assert_eq!(
        external(
            &root,
            "repaired",
            "SELECT * FROM signals.renamed ORDER BY source_key,source_sequence"
        ),
        origins
    );
    assert_eq!(
        external(&root, "unrelated", "SELECT * FROM personal.keep")["rows"],
        json!([[42]])
    );
    let archive = dir.path().join("archive");
    library.backup(&archive, &c).unwrap();
    drop(library);
    std::fs::remove_dir_all(&root).unwrap();
    for (name, archive) in [("restored", archive)] {
        let destination = dir.path().join(name);
        let mut callbacks = 0;
        let failed = Library::restore_with_progress(&archive, &destination, &c, || {
            callbacks += 1;
            // Restore calls progress after archive verification, then immediately
            // before publishing the fully reconstructed and synced staging tree.
            if callbacks == 2 {
                Err(Error::new("injected", "late prepublication"))
            } else {
                Ok(())
            }
        });
        assert_eq!(
            callbacks, 2,
            "The final prepublication boundary must be reached"
        );
        assert_eq!(failed.unwrap_err().code, "injected");
        assert!(!destination.exists());
        assert!(!std::fs::read_dir(dir.path()).unwrap().any(|entry| {
            entry
                .unwrap()
                .file_name()
                .to_string_lossy()
                .starts_with(".hawk-archive-")
        }));
        Library::restore(&archive, &destination, &c).unwrap();
        for alias in ["moved_a", "moved_b"] {
            assert_eq!(
                external(
                    &destination,
                    alias,
                    "SELECT * FROM signals.renamed ORDER BY source_key,source_sequence"
                ),
                origins
            );
            assert_eq!(
                external(
                    &destination,
                    alias,
                    "SELECT * FROM catalog.name_bindings ORDER BY ALL"
                )["rows"],
                identities
            );
        }
        let restored = Library::open(&destination).unwrap();
        restored.regenerate(&sources[0], &c).unwrap();
        assert_eq!(
            external(
                &destination,
                "regenerated",
                "SELECT * FROM signals.robot ORDER BY source_key,source_sequence"
            ),
            origins
        );
    }
}

#[test]
fn old_metadata_is_rejected_without_external_mutation() {
    for version in [5, 6, 7, 8, 10] {
        let dir = tempfile::tempdir().unwrap();
        let root = dir.path().join("library");
        let library = Library::open(&root).unwrap();
        let c = Control::default();
        library.create_robot("Robot", 2026, None, &c).unwrap();
        mutate(
            &root,
            &format!("UPDATE catalog.library SET schema_version={version}"),
        );
        let before = native_library_metadata(&root);
        assert_eq!(
            library.repair_publication(&c).unwrap_err().code,
            "unsupported_schema"
        );
        assert_eq!(
            library
                .query("SELECT 1", Default::default(), &c)
                .unwrap_err()
                .code,
            "unsupported_schema"
        );
        assert_eq!(native_library_metadata(&root), before);
    }
}
