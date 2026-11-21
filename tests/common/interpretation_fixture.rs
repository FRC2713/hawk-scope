#![allow(dead_code)]
use std::path::Path;

// Literal source observations from the approved contract, independent of SQL views.
pub fn write(path: &Path, fields: &[(&str, &str)], observations: &[(u32, u64, Vec<u8>)]) {
    let mut bytes = b"WPILOG\x00\x01\x00\x00\x00\x00".to_vec();
    fn record(bytes: &mut Vec<u8>, entry: u32, time: u64, payload: &[u8]) {
        bytes.push(0x7f);
        bytes.extend(entry.to_le_bytes());
        bytes.extend((payload.len() as u32).to_le_bytes());
        bytes.extend(time.to_le_bytes());
        bytes.extend(payload);
    }
    for (i, (name, kind)) in fields.iter().enumerate() {
        let mut payload = vec![0];
        payload.extend((i as u32 + 1).to_le_bytes());
        for text in [*name, *kind, ""] {
            payload.extend((text.len() as u32).to_le_bytes());
            payload.extend(text.as_bytes());
        }
        record(&mut bytes, 0, 0, &payload);
    }
    for (entry, time, payload) in observations {
        record(&mut bytes, *entry, *time, payload);
    }
    std::fs::write(path, bytes).unwrap();
}
pub fn integers(path: &Path, observations: &[(u32, u64, i64)]) {
    write(
        path,
        &[("x", "int64"), ("y", "int64")],
        &observations
            .iter()
            .map(|(entry, time, value)| (*entry, *time, value.to_le_bytes().to_vec()))
            .collect::<Vec<_>>(),
    );
}
pub fn session_a(path: &Path) {
    integers(
        path,
        &[
            (1, 10, 9007199254740993),
            (1, 10, 42),
            (2, 15, 7),
            (2, 20, 8),
            (2, 2, 9),
            (1, 3, 5),
        ],
    );
}
pub fn session_b(path: &Path) {
    integers(path, &[(2, 10, 11), (1, 12, 6)]);
}

pub fn control() -> super::interpretation_core::Control {
    super::interpretation_core::Control::new(std::time::Duration::from_secs(30))
}
pub fn import(
    library: &super::interpretation_core::Library,
    path: &Path,
    robot: &str,
    destination: super::interpretation_core::import::ImportDestination,
) -> String {
    use super::interpretation_core::import::*;
    let result = library
        .import_selection_with_progress(
            &[path.to_owned()],
            robot,
            ImportOptions::default(),
            &ImportSelection {
                destination,
                run_directory: None,
            },
            &control(),
            |_, _| Ok(()),
        )
        .unwrap();
    match &result.files[0].outcome {
        ImportFileOutcome::Completed { data } => data.source_id.clone(),
        other => panic!("{other:?}"),
    }
}
pub fn field(library: &super::interpretation_core::Library, source: &str, name: &str) -> String {
    library.query(&format!("SELECT column_name FROM catalog.fields WHERE source_id='{source}' AND name='{name}'"), Default::default(), &control()).unwrap().rows[0][0].as_str().unwrap().to_owned()
}
pub fn declaration(
    library: &super::interpretation_core::Library,
    source: &str,
    name: &str,
) -> String {
    library
        .query(
            &format!("SELECT id FROM catalog.fields WHERE source_id='{source}' AND name='{name}'"),
            Default::default(),
            &control(),
        )
        .unwrap()
        .rows[0][0]
        .as_str()
        .unwrap()
        .to_owned()
}
pub fn comparison(
    library: &super::interpretation_core::Library,
    robot: &str,
    sources: &[String],
) -> String {
    let branches = sources.iter().enumerate().map(|(i, source)| {
        let x=field(library,source,"x"); let y=field(library,source,"y");
        format!("SELECT 'S{}' AS session,_hs_source_sequence AS sequence,_hs_source_time_us AS time,_hs_segment_id AS segment,_hs_session_time_us AS session_time,_hs_offset_us AS offset,_hs_alignment_method AS method,_hs_uncertainty_us AS uncertainty,{x} AS x,{y} AS y,{x}_origin_sequence AS x_origin_sequence,{x}_origin_time_us AS x_origin_time,{y}_origin_sequence AS y_origin_sequence,{y}_origin_time_us AS y_origin_time FROM lake.analytical.robot_{robot} WHERE _hs_source_id='{source}'",i+1)
    }).collect::<Vec<_>>();
    format!("{} ORDER BY session,sequence", branches.join(" UNION ALL "))
}
pub fn expected() -> Vec<Vec<serde_json::Value>> {
    serde_json::from_str::<serde_json::Value>(include_str!(
        "../fixtures/interpretation-expected.json"
    ))
    .unwrap()["rows"]
        .as_array()
        .unwrap()
        .iter()
        .map(|r| r.as_array().unwrap().clone())
        .collect()
}

pub fn raw_comparison(
    library: &super::interpretation_core::Library,
    robot: &str,
    sources: &[String],
) -> String {
    let branches=sources.iter().enumerate().map(|(index,source)|{
        let x=field(library,source,"x"); let y=field(library,source,"y");
        format!("SELECT 'S{}' AS session,_hs_source_sequence AS sequence,_hs_source_time_us AS time,{x} AS x,{y} AS y FROM lake.raw.robot_{robot} WHERE _hs_source_id='{source}'",index+1)
    }).collect::<Vec<_>>();
    format!("{} ORDER BY session,sequence", branches.join(" UNION ALL "))
}
pub fn raw_expected() -> Vec<Vec<serde_json::Value>> {
    serde_json::from_str::<serde_json::Value>(include_str!(
        "../fixtures/interpretation-expected.json"
    ))
    .unwrap()["raw_rows"]
        .as_array()
        .unwrap()
        .iter()
        .map(|r| r.as_array().unwrap().clone())
        .collect()
}
