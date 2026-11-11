use hawk_scope::core::{
    Control, Library,
    import::decode_value,
    query::{Limits, encode},
};
use sha2::{Digest, Sha256};
use std::{collections::HashMap, path::PathBuf, time::Duration};
use wpilog_polars::datalog::DataLogReader;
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
                    encode(decode_value(&r, kind).unwrap()).unwrap()
                ]);
                hash.update(serde_json::to_vec(&row).unwrap());
                *count += 1;
                sequence += 1;
            }
        }
        assert_eq!(sequence, imported.observations);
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
