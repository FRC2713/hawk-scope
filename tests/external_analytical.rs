mod common;
use common::interpretation_fixture as fixture;
use hawk_scope::core::{Library, import::ImportDestination, mappings::SignalInput, query::Limits};
use serde_json::{Value, json};
use std::{
    io::{BufRead, BufReader, Write},
    path::Path,
    process::{Command, Stdio},
    time::Instant,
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

#[test]
fn durable_analytical_exact_oracle_origins_bindings_and_regeneration() {
    let dir = tempfile::tempdir().unwrap();
    let root = dir.path().join("library");
    let library = Library::open(&root).unwrap();
    let robot = library
        .create_robot("Robot", 2026, None, &fixture::control())
        .unwrap();
    let mut sources = Vec::new();
    for (name, write) in [
        ("A", fixture::session_a as fn(&Path)),
        ("B", fixture::session_b as fn(&Path)),
    ] {
        let path = dir.path().join(format!("{name}.wpilog"));
        write(&path);
        let start = Instant::now();
        sources.push(fixture::import(
            &library,
            &path,
            &robot,
            ImportDestination::CreateSession { label: name.into() },
        ));
        println!("publisher {name}: {:?}", start.elapsed());
    }
    let sql = fixture::comparison(&library, &robot, &sources);
    let raw = fixture::raw_comparison(&library, &robot, &sources);
    let start = Instant::now();
    let snapshot = library.snapshot(&fixture::control()).unwrap();
    println!("adapter snapshot validation: {:?}", start.elapsed());
    for (sql, oracle) in [(&sql, fixture::expected()), (&raw, fixture::raw_expected())] {
        let start = Instant::now();
        let result = snapshot
            .execute(sql, Limits::default(), &fixture::control())
            .unwrap();
        println!("adapter preparation/query: {:?}", start.elapsed());
        assert_eq!(result.rows, oracle);
        for alias in ["reader_a", "reader_b"] {
            let start = Instant::now();
            let result = external(&root, alias, &sql.replace("memory.", &format!("{alias}.")));
            println!("external attach/bind/query {alias}: {:?}", start.elapsed());
            assert_eq!(encoded(result["rows"].clone()), json!(oracle));
        }
    }
    let names = library
        .readable_names(Some(&robot), &fixture::control())
        .unwrap();
    let x = names
        .fields
        .iter()
        .find(|f| f.source_id.as_deref() == Some(&sources[0]) && f.label == "x")
        .unwrap();
    let expected = json!([
        ["9007199254740993", x.entity_id, sources[0], "0", "10", "10"],
        ["42", x.entity_id, sources[0], "1", "10", "10"],
        ["42", x.entity_id, sources[0], "1", "10", "10"],
        ["42", x.entity_id, sources[0], "1", "10", "10"],
        [null, null, null, null, null, null],
        ["5", x.entity_id, sources[0], "5", "3", null]
    ]);
    let origin_sql = format!(
        "SELECT x,x_origin_field_id,x_origin_source_id,x_origin_sequence,x_origin_time_us,x_origin_session_time_us FROM signals.robot WHERE source_key='{}' ORDER BY source_sequence",
        names
            .sources
            .iter()
            .find(|s| s.entity_id == sources[0])
            .unwrap()
            .key
    );
    assert_eq!(
        encoded(external(&root, "reader_c", &origin_sql)["rows"].clone()),
        expected
    );
    assert_eq!(
        external(&root, "type_reader", &origin_sql)["types"],
        json!(["BIGINT", "VARCHAR", "VARCHAR", "BIGINT", "BIGINT", "BIGINT"])
    );
    let views = external(
        &root,
        "reader_d",
        "SELECT schema_name,sql FROM duckdb_views() WHERE database_name='reader_d' AND schema_name IN ('raw','analytical','observations','signals') ORDER BY schema_name,view_name",
    );
    assert_eq!(views["rows"].as_array().unwrap().len(), 4);
    for row in views["rows"].as_array().unwrap() {
        let sql = row[1].as_str().unwrap();
        assert!(!sql.contains("memory."));
        assert!(!sql.contains("lake."));
    }
    library
        .regenerate(&sources[0], &fixture::control())
        .unwrap();
    assert_eq!(
        encoded(external(&root, "reader_e", &origin_sql)["rows"].clone()),
        expected
    );
    for line in hawk_scope::diagnostics::snapshot()
        .entries
        .iter()
        .filter(|s| s.contains("raw_publication_generated"))
    {
        println!("{line}");
    }
}

#[test]
fn mapping_changes_preserve_held_graph_and_reject_stale_edits() {
    let dir = tempfile::tempdir().unwrap();
    let root = dir.path().join("library");
    let library = Library::open(&root).unwrap();
    let robot = library
        .create_robot("Robot", 2026, None, &fixture::control())
        .unwrap();
    let path = dir.path().join("one.wpilog");
    fixture::integers(&path, &[(1, 10, 7), (2, 20, 9)]);
    let source = fixture::import(
        &library,
        &path,
        &robot,
        ImportDestination::CreateSession {
            label: "One".into(),
        },
    );
    let x = fixture::field(&library, &source, "x")[2..].to_owned();
    let signal = library
        .create_signal(
            &robot,
            &SignalInput {
                name: "speed".into(),
                aliases: vec![],
                field_ids: vec![x],
                assert_equivalent: true,
            },
            &fixture::control(),
        )
        .unwrap();
    let held = library.snapshot(&fixture::control()).unwrap();
    let sql = "SELECT speed FROM signals.robot ORDER BY source_sequence";
    assert_eq!(
        encoded(external(&root, "before", sql)["rows"].clone()),
        json!([["7"], ["7"]])
    );
    library
        .remove_signal(
            &robot,
            &signal.id,
            signal.revision,
            Some(&signal.id),
            &fixture::control(),
        )
        .unwrap();
    assert_eq!(
        json!(
            held.execute(sql, Limits::default(), &fixture::control())
                .unwrap()
                .rows
        ),
        json!([["7"], ["7"]])
    );
    assert!(
        library
            .query(sql, Limits::default(), &fixture::control())
            .is_err()
    );
    assert!(
        library
            .remove_signal(
                &robot,
                &signal.id,
                signal.revision,
                Some(&signal.id),
                &fixture::control()
            )
            .is_err()
    );
    assert_eq!(
        external(
            &root,
            "after",
            "SELECT x,y FROM signals.robot ORDER BY source_sequence"
        )["rows"],
        json!([[7, null], [7, 9]])
    );
}

#[test]
fn held_external_prepared_interpretation_and_dynamic_alignment() {
    use common::query_consistency_fixture::Fixture;
    let dir = tempfile::tempdir().unwrap();
    let root = dir.path().join("library");
    let library = Library::open(&root).unwrap();
    let robot = library
        .create_robot("Robot", 2026, None, &fixture::control())
        .unwrap();
    let mut f = Fixture::new(&library, dir.path(), &robot);
    let sql = f.sql().replace("memory.", "external_reader.");
    let mut process = Command::new("python")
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
    let mut input = process.stdin.take().unwrap();
    let mut output = BufReader::new(process.stdout.take().unwrap());
    let mut request = |sql: &str| -> Value {
        writeln!(input, "{}", serde_json::to_string(sql).unwrap()).unwrap();
        input.flush().unwrap();
        let mut line = String::new();
        assert!(output.read_line(&mut line).unwrap() > 0);
        serde_json::from_str(&line).unwrap()
    };
    request("BEGIN");
    request(&format!("PREPARE held AS {sql}"));
    assert_eq!(encoded(request("EXECUTE held")), json!(f.expected(false)));
    let definitions = external(
        &root,
        "before_alignment",
        "SELECT stored_hash FROM discovery.publications",
    );
    let preview = library
        .preview_alignment_candidate(&f.request(), &fixture::control())
        .unwrap();
    library
        .apply_alignment_candidate(&preview.html, &preview.digest, &fixture::control())
        .unwrap();
    assert_eq!(
        external(
            &root,
            "after_alignment",
            "SELECT stored_hash FROM discovery.publications"
        ),
        definitions
    );
    assert_eq!(encoded(request("EXECUTE held")), json!(f.expected(false)));
    f.publish(&library);
    library
        .update_practice(&robot, &f.session, "Changed", &[], &fixture::control())
        .unwrap();
    library
        .set_query_name("robot", &robot, 1, "renamed", &fixture::control())
        .unwrap();
    assert_eq!(encoded(request("EXECUTE held")), json!(f.expected(false)));
    request("COMMIT");
    assert_eq!(encoded(request("EXECUTE held")), json!(f.expected(true)));
    assert_eq!(
        request("SELECT DISTINCT session_name FROM signals.renamed"),
        json!([["Changed"]])
    );
    drop(request);
    drop(input);
    assert!(process.wait().unwrap().success());
    f.assert_rejected_writes(&library);
}
