use super::interpretation_core::{Control, Library, query::Limits};

pub fn assert_complete_source(
    library: &Library,
    robot: &str,
    source: &str,
    original: &[u8],
    changed: bool,
    extra: usize,
) {
    assert_eq!(
        std::fs::read(library.root.join(format!("originals/{source}.wpilog"))).unwrap(),
        original
    );
    let fields = library
        .discover("fields", Some(robot), &Control::default())
        .unwrap();
    assert!(fields.complete);
    let bound: Vec<_> = fields.rows.iter().filter(|row| row[2] == source).collect();
    assert_eq!(bound.len(), 5);
    let mut columns = Vec::new();
    for (name, kind) in [
        ("/value", "int64"),
        ("/array", "int64[]"),
        ("/opaque", "struct:Missing"),
        ("/.schema/Example", "structschema"),
        ("/reused", "double"),
    ] {
        let field = bound.iter().find(|row| row[5] == name).unwrap();
        assert_eq!(field[1], robot);
        assert_eq!(field[6], kind);
        columns.push(field[7].as_str().unwrap());
    }
    let data = library.query(&format!("SELECT _hs_source_sequence,_hs_source_time_us,{} FROM lake.raw.robot_{robot} WHERE _hs_source_id='{source}' ORDER BY _hs_source_sequence", columns.join(",")), Limits { rows: 1_000_000, bytes: 64 * 1024 * 1024 }, &Control::default()).unwrap();
    assert!(data.complete);
    assert_eq!(data.rows.len(), 6 + extra);
    let expected = serde_json::json!([
        ["0", "10", "9007199254740993", null, null, null, null],
        [
            "1",
            "10",
            if changed { "43" } else { "42" },
            null,
            null,
            null,
            null
        ],
        [
            "2",
            "11",
            null,
            ["1", "9223372036854775807"],
            null,
            null,
            null
        ],
        ["3", "12", null, null, "AP8B", null, null],
        ["4", "12", null, null, null, "aW50NjQgdmFsdWU7", null],
        ["5", "14", null, null, null, null, 1.5]
    ]);
    assert_eq!(serde_json::json!(&data.rows[..6]), expected);
    for (sequence, row) in data.rows.iter().enumerate().skip(6) {
        assert_eq!(
            serde_json::json!(row),
            serde_json::json!([sequence.to_string(), "100", null, null, null, null, 2.0])
        );
    }
}
