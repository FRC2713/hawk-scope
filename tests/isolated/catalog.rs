use crate::common;
use hawk_scope::core::{Control, query::Limits};

#[test]
fn running_query_times_out() {
    let _alone = crate::alone();
    let (_d, l, _r) = common::setup();
    let c = Control::new(std::time::Duration::from_millis(500));
    let error = l
        .query(
            "SELECT sum(a.range*b.range) FROM range(1000000000) a CROSS JOIN range(1000000000) b",
            Limits::default(),
            &c,
        )
        .unwrap_err();
    assert_eq!(error.code, "timeout");
    assert_eq!(
        l.query("SELECT 1", Limits::default(), &Default::default())
            .unwrap()
            .rows
            .len(),
        1
    );
}

#[test]
fn snapshot_preparation_honors_deadline_and_releases_resources() {
    let _alone = crate::alone();
    let (_directory, library, _robot) = common::setup();
    let started = std::time::Instant::now();
    let control = Control::new(std::time::Duration::from_millis(1));
    match library.snapshot(&control) {
        Err(error) => assert_eq!(error.code, "timeout"),
        Ok(_) => panic!("Snapshot preparation ignored its deadline"),
    }
    assert!(started.elapsed() < std::time::Duration::from_secs(5));
    assert_eq!(
        library
            .query("SELECT 1", Limits::default(), &Control::default())
            .unwrap()
            .rows,
        vec![vec![serde_json::json!(1)]]
    );
}

#[test]
fn streaming_row_and_serialized_byte_limits_are_bounded() {
    let _alone = crate::alone();
    let (_d, library, _r) = common::setup();
    let result = library
        .query(
            "SELECT range AS x, range AS x FROM range(1000000000000)",
            Limits {
                rows: 2,
                bytes: 1024,
            },
            &Control::new(std::time::Duration::from_secs(5)),
        )
        .unwrap();
    assert_eq!(
        serde_json::json!(result.rows),
        serde_json::json!([["0", "0"], ["1", "1"]])
    );
    assert_eq!(result.columns[0].name, result.columns[1].name);
    assert_eq!(result.limit_reason.unwrap()["kind"], "rows");
    let result = library.query("SELECT range, 'a moderately long value with escaping \" and unicode λ' FROM range(1000)", Limits { rows: 1000, bytes: 1024 }, &Control::default()).unwrap();
    assert!(!result.complete);
    assert_eq!(result.limit_reason.as_ref().unwrap()["kind"], "bytes");
    assert!(!result.rows.is_empty());
    assert!(serde_json::to_vec(&result).unwrap().len() <= 1024);
}
