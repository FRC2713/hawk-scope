use base64::Engine;
use hawk_scope::core::{Control, Library, query::Limits};
use serde_json::{Value, json};
use sha2::{Digest, Sha256};
use std::{collections::HashMap, path::PathBuf, time::Duration};
use wpilog_polars::datalog::{DataLogReader, DataLogRecord};
#[path = "common/throughput_fixture.rs"]
mod throughput_fixture;
// This oracle deliberately does not call the importer or production result
// encoder: expected values come directly from the pinned decoder's record API.
fn expected_value(record: &DataLogRecord<'_>, kind: &str) -> Value {
    fn float(value: f64) -> Value {
        if value.is_nan() {
            json!("NaN")
        } else if value == f64::INFINITY {
            json!("Infinity")
        } else if value == f64::NEG_INFINITY {
            json!("-Infinity")
        } else {
            json!(value)
        }
    }
    match kind {
        "boolean" => json!(record.get_boolean().unwrap()),
        "int64" => json!(record.get_integer().unwrap().to_string()),
        "float" => float(f64::from(record.get_float().unwrap())),
        "double" => float(record.get_double().unwrap()),
        "string" | "json" => json!(record.get_string()),
        "boolean[]" => json!(record.get_boolean_array()),
        "int64[]" => json!(
            record
                .get_integer_array()
                .unwrap()
                .into_iter()
                .map(|v| v.to_string())
                .collect::<Vec<_>>()
        ),
        "float[]" => Value::Array(
            record
                .get_float_array()
                .unwrap()
                .into_iter()
                .map(|v| float(f64::from(v)))
                .collect(),
        ),
        "double[]" => Value::Array(
            record
                .get_double_array()
                .unwrap()
                .into_iter()
                .map(float)
                .collect(),
        ),
        "string[]" => json!(record.get_string_array().unwrap()),
        _ => json!(base64::engine::general_purpose::STANDARD.encode(record.data)),
    }
}

#[test]
fn small_mixed_type_import_matches_every_decoder_tuple() {
    let temp = tempfile::tempdir().unwrap();
    let input = temp.path().join("mixed.wpilog");
    throughput_fixture::throughput_fixture(&input, 7, 4, 160);
    let bytes = std::fs::read(&input).unwrap();
    let library = Library::open(temp.path().join("library")).unwrap();
    let control = Control::default();
    let robot = library
        .create_robot("Mixed types", 2026, None, &control)
        .unwrap();
    let imported = library.import(&input, &robot, &control).unwrap();
    let retained = std::fs::read(
        library
            .root
            .join(format!("originals/{}.wpilog", imported.source_id)),
    )
    .unwrap();
    assert_eq!(Sha256::digest(&retained), Sha256::digest(&bytes));

    let mut active = HashMap::new();
    let mut expected: Vec<(u32, String, String, Vec<Vec<Value>>)> = Vec::new();
    let mut expected_controls = Vec::new();
    let mut sequence = 0i64;
    for (record_sequence, item) in DataLogReader::new(&bytes).records().unwrap().enumerate() {
        let record = item.unwrap();
        if record.is_control() {
            expected_controls.push(vec![
                json!(record_sequence.to_string()),
                json!(record.timestamp.to_string()),
                json!(base64::engine::general_purpose::STANDARD.encode(record.data)),
            ]);
            if record.is_start() {
                let start = record.get_start_data().unwrap();
                active.insert(start.entry, expected.len());
                expected.push((start.entry, start.name, start.type_name, Vec::new()));
            } else if record.is_finish() {
                active.remove(&record.get_finish_entry().unwrap());
            }
        } else {
            let (_, _, kind, rows) = &mut expected[active[&record.entry]];
            rows.push(vec![
                json!(sequence.to_string()),
                json!(record.timestamp.to_string()),
                expected_value(&record, kind),
            ]);
            sequence += 1;
        }
    }
    assert_eq!(sequence, 198, "Keep this complete oracle small");
    assert_eq!(sequence, imported.observations);
    let fields = library.discover("fields", Some(&robot), &control).unwrap();
    assert!(fields.complete);
    assert_eq!(fields.rows.len(), expected.len());
    let snapshot = library.snapshot(&control).unwrap();
    for field in &fields.rows {
        let lifecycle: usize = field[4].as_str().unwrap().parse().unwrap();
        let (entry, name, kind, expected_rows) = &expected[lifecycle];
        assert_eq!(field[2], imported.source_id);
        assert_eq!(field[3], entry.to_string());
        assert_eq!(field[5], name.as_str());
        assert_eq!(field[6], kind.as_str());
        let column = field[7].as_str().unwrap();
        let actual = snapshot.execute(&format!("SELECT _hs_source_sequence,_hs_source_time_us,{column} FROM memory.raw.robot_{robot} WHERE {column} IS NOT NULL ORDER BY _hs_source_sequence"), Limits::default(), &control).unwrap();
        assert!(actual.complete);
        // Comparing the full serialized tuples also distinguishes -0.0 from 0.0;
        // serde_json's numeric equality alone considers those values equal.
        assert_eq!(
            serde_json::to_vec(&actual.rows).unwrap(),
            serde_json::to_vec(expected_rows).unwrap(),
            "Exact tuple mismatch for lifecycle {lifecycle}: {name} ({kind})"
        );
    }
    let controls = snapshot.execute(&format!("SELECT record_sequence,source_time_us,payload FROM catalog.controls WHERE source_id='{}' ORDER BY record_sequence", imported.source_id), Limits::default(), &control).unwrap();
    assert!(controls.complete);
    assert_eq!(controls.rows, expected_controls);
    let count = snapshot
        .execute(
            &format!("SELECT count(*) FROM memory.raw.robot_{robot}"),
            Limits::default(),
            &control,
        )
        .unwrap();
    assert_eq!(count.rows[0][0], sequence.to_string());
}

#[test]
#[ignore = "requires private Q5 and practice fixtures; run verify-story-2-1.ps1"]
fn private_fixtures_match_pinned_record_api() {
    for env in ["HAWK_SCOPE_Q5", "HAWK_SCOPE_PRACTICE"] {
        let input = PathBuf::from(
            std::env::var_os(env).unwrap_or_else(|| panic!("{env} must name the real fixture")),
        );
        assert!(input.is_file(), "{} missing", input.display());
        let temp = tempfile::tempdir().unwrap();
        let library = Library::open(temp.path()).unwrap();
        let control = Control::new(Duration::from_secs(1800));
        let robot = library
            .create_robot("Fixture robot", 2026, Some(2713), &control)
            .unwrap();
        let imported = library.import(&input, &robot, &control).unwrap();
        eprintln!("{env}: imported {} observations", imported.observations);
        let fields = library.discover("fields", Some(&robot), &control).unwrap();
        assert!(fields.complete, "Field discovery was truncated");
        let bytes = std::fs::read(&input).unwrap();
        assert_eq!(
            bytes,
            std::fs::read(
                temp.path()
                    .join(format!("originals/{}.wpilog", imported.source_id))
            )
            .unwrap()
        );
        let mut active = HashMap::new();
        let mut expected = Vec::new();
        let mut sequence = 0i64;
        for item in DataLogReader::new(&bytes).records().unwrap() {
            let r = item.unwrap();
            if r.is_start() {
                let s = r.get_start_data().unwrap();
                active.insert(s.entry, expected.len());
                expected.push((s.type_name, Sha256::new(), 0usize));
            } else if r.is_finish() {
                active.remove(&r.get_finish_entry().unwrap());
            } else if !r.is_control() {
                let (kind, hash, count) = &mut expected[active[&r.entry]];
                let row = serde_json::json!([
                    sequence.to_string(),
                    r.timestamp.to_string(),
                    expected_value(&r, kind)
                ]);
                hash.update(serde_json::to_vec(&row).unwrap());
                *count += 1;
                sequence += 1;
            }
        }
        assert_eq!(sequence, imported.observations);
        assert_eq!(
            fields.rows.len(),
            expected.len(),
            "Every decoder entry lifecycle must have a field binding"
        );
        let snapshot = library.snapshot(&control).unwrap();
        for field in &fields.rows {
            let lifecycle: usize = field[4].as_str().unwrap().parse().unwrap();
            let column = field[7].as_str().unwrap();
            let (kind, hash, count) = &expected[lifecycle];
            assert_eq!(field[6], kind.as_str());
            let data=snapshot.execute(&format!("SELECT _hs_source_sequence,_hs_source_time_us,{column} FROM memory.raw.robot_{robot} WHERE {column} IS NOT NULL ORDER BY _hs_source_sequence"),Limits{rows:1_000_000,bytes:64*1024*1024},&control).unwrap();
            assert!(
                data.complete,
                "Fixture field exceeded comparison limit: {}",
                field[5]
            );
            assert_eq!(data.rows.len(), *count);
            let mut actual = Sha256::new();
            for row in data.rows {
                actual.update(serde_json::to_vec(&row).unwrap());
            }
            assert_eq!(
                actual.finalize(),
                hash.clone().finalize(),
                "Preservation mismatch: {}",
                field[5]
            );
        }
        let sessions = library
            .discover("sessions", Some(&robot), &control)
            .unwrap();
        assert_eq!(sessions.rows.len(), 1);
        if env == "HAWK_SCOPE_Q5" {
            assert_eq!(sessions.rows[0][2], "match");
            assert_eq!(sessions.rows[0][3], "MAREA");
            assert_eq!(sessions.rows[0][4], "5");
        } else {
            assert_eq!(sessions.rows[0][2], "practice");
        }
        eprintln!("{env}: every field's ordered values/timestamps matched pinned decoder");
    }
}
