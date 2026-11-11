mod common;
use hawk_scope::core::{Control, Library, query::Limits};
#[test]
fn retained_faithful_duplicate_and_reopen() {
    let (dir, library, robot) = common::setup();
    let path = dir.path().join("input.wpilog");
    common::fixture(&path, false);
    let c = Control::default();
    let imported = library.import(&path, &robot, &c).unwrap();
    assert_eq!(imported.observations, 6);
    let retained = dir
        .path()
        .join(format!("originals/{}.wpilog", imported.source_id));
    assert_eq!(
        std::fs::read(&path).unwrap(),
        std::fs::read(retained).unwrap()
    );
    let fields = library.discover("fields", Some(&robot), &c).unwrap();
    assert_eq!(fields.rows.len(), 5);
    let int_column = fields.rows.iter().find(|r| r[5] == "/value").unwrap()[7]
        .as_str()
        .unwrap();
    let data=library.query(&format!("SELECT _hs_source_sequence,_hs_source_time_us,{int_column} FROM memory.raw.robot_{robot} WHERE {int_column} IS NOT NULL ORDER BY _hs_source_sequence"),Limits::default(),&c).unwrap();
    assert_eq!(
        data.rows[0],
        vec![
            serde_json::json!("0"),
            serde_json::json!("10"),
            serde_json::json!("9007199254740993")
        ]
    );
    assert_eq!(data.rows[1][2], "42");
    let renamed = dir.path().join("renamed.wpilog");
    std::fs::copy(&path, &renamed).unwrap();
    assert_eq!(
        library.import(&renamed, &robot, &c).unwrap().status,
        "duplicate_skipped"
    );
    let other = library.create_robot("Other", 2025, None, &c).unwrap();
    assert_eq!(
        library.import(&path, &other, &c).unwrap_err().code,
        "required_choice"
    );
    common::fixture(&path, true);
    assert_eq!(
        library.import(&path, &robot, &c).unwrap().status,
        "imported"
    );
    let reopened = Library::open(dir.path()).unwrap();
    assert_eq!(
        reopened.discover("sources", None, &c).unwrap().rows.len(),
        2
    );
    assert_eq!(
        reopened.discover("robots", None, &c).unwrap().rows[0][0],
        other
    );
}
#[test]
fn query_mutations_rejected_and_exact_values() {
    let (_dir, library, _) = common::setup();
    let c = Control::default();
    for sql in [
        "DELETE FROM catalog.robots",
        "SELECT 1; DROP TABLE catalog.robots",
        "COPY (SELECT 1) TO 'oops.csv'",
        "SELECT * FROM sqlite_query('__ducklake_metadata_lake','DELETE FROM ducklake_snapshot')",
        "SELECT * FROM query('DELETE FROM catalog.robots')",
        "WITH x AS (SELECT nextval('s')) SELECT * FROM x",
        "CALL ducklake_expire_snapshots('lake')",
        "SELECT 1 INTO danger",
        "SET enable_external_access=true",
    ] {
        assert!(library.query(sql, Limits::default(), &c).is_err(), "{sql}");
    }
    assert_eq!(library.discover("robots", None, &c).unwrap().rows.len(), 1);
    let result = library
        .query(
            "WITH x AS (SELECT 1 n UNION ALL SELECT 2) SELECT n, sum(n) OVER () FROM x ORDER BY n",
            Limits::default(),
            &c,
        )
        .unwrap();
    assert_eq!(result.rows.len(), 2);
    let result=library.query("SELECT 9007199254740993::BIGINT AS x, NULL::BIGINT AS x, from_base64('AP8=') b, [1::BIGINT,9223372036854775807] a",Limits::default(),&c).unwrap();
    assert_eq!(result.columns[0].name, result.columns[1].name);
    assert_eq!(result.rows[0][0], "9007199254740993");
    assert!(result.rows[0][1].is_null());
    assert_eq!(result.rows[0][2], "AP8=");
    assert_eq!(
        result.rows[0][3],
        serde_json::json!(["1", "9223372036854775807"])
    );
    let result = library
        .query(
            "SELECT * FROM range(4)",
            Limits {
                rows: 2,
                bytes: 1024,
            },
            &c,
        )
        .unwrap();
    assert!(!result.complete);
    assert_eq!(result.rows.len(), 2);
    let cancelled = Control::default();
    cancelled.cancel();
    assert_eq!(
        library
            .query("SELECT 1", Limits::default(), &cancelled)
            .unwrap_err()
            .code,
        "cancelled"
    );
}
#[test]
fn failed_decode_preserves_existing() {
    let (dir, l, r) = common::setup();
    let p = dir.path().join("input.wpilog");
    common::fixture(&p, false);
    l.import(&p, &r, &Default::default()).unwrap();
    std::fs::write(&p, b"bad").unwrap();
    assert!(l.import(&p, &r, &Default::default()).is_err());
    assert_eq!(
        l.discover("sources", None, &Default::default())
            .unwrap()
            .rows
            .len(),
        1
    );
}
#[test]
fn injected_failures_and_cancellation_are_atomic() {
    use hawk_scope::core::{Error, import::ImportPhase};
    let (dir, l, r) = common::setup();
    let p = dir.path().join("input.wpilog");
    common::fixture(&p, false);
    l.import(&p, &r, &Default::default()).unwrap();
    common::fixture(&p, true);
    for phase in [
        ImportPhase::Reading,
        ImportPhase::Prepared,
        ImportPhase::Writing,
        ImportPhase::BeforeCommit,
    ] {
        let outcome = l.import_with_progress(&p, &r, &Default::default(), |at| {
            if at == phase {
                Err(Error::new("injected_io", "Injected read/write failure"))
            } else {
                Ok(())
            }
        });
        assert_eq!(outcome.unwrap_err().code, "injected_io");
        assert_eq!(
            l.discover("sources", None, &Default::default())
                .unwrap()
                .rows
                .len(),
            1
        );
    }
    let c = Control::default();
    let outcome = l.import_with_progress(&p, &r, &c, |at| {
        if at == ImportPhase::Writing {
            c.cancel()
        }
        Ok(())
    });
    assert_eq!(outcome.unwrap_err().code, "cancelled");
    assert_eq!(
        l.discover("sources", None, &Default::default())
            .unwrap()
            .rows
            .len(),
        1
    );
}
#[test]
fn running_query_times_out() {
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
fn nested_unsigned_huge_integers_do_not_silently_wrap() {
    let (_d, library, _r) = common::setup();
    let error = library
        .query(
            "SELECT [340282366920938463463374607431768211455::UHUGEINT]",
            Limits::default(),
            &Control::default(),
        )
        .unwrap_err();
    assert_eq!(error.code, "unsupported_result_type");
}
