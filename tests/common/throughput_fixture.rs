//! Deterministic logs with distinct contents for storage-growth benchmarks.
#![allow(dead_code)]
use std::path::Path;

pub fn throughput_fixture(path: &Path, variant: u32, cold_fields: usize, hot_samples: usize) {
    let mut out = b"WPILOG\x00\x01\x00\x00\x00\x00".to_vec();
    let cases: Vec<(&str, Vec<Vec<u8>>)> = vec![
        ("boolean", vec![vec![0], vec![1]]),
        (
            "int64",
            vec![
                i64::MIN.to_le_bytes().to_vec(),
                i64::MAX.to_le_bytes().to_vec(),
                9007199254740993i64.to_le_bytes().to_vec(),
                // Preserve repeated unchanged observations at the same timestamp.
                9007199254740993i64.to_le_bytes().to_vec(),
            ],
        ),
        (
            "float",
            [0.0f32, -0.0, f32::INFINITY, f32::NEG_INFINITY, f32::NAN]
                .into_iter()
                .map(|v| v.to_le_bytes().to_vec())
                .collect(),
        ),
        (
            "double",
            [0.0f64, -0.0, f64::INFINITY, f64::NEG_INFINITY, f64::NAN]
                .into_iter()
                .map(|v| v.to_le_bytes().to_vec())
                .collect(),
        ),
        (
            "string",
            vec![
                vec![],
                "héllo\0世界".as_bytes().to_vec(),
                vec![b'x'; 128 * 1024],
            ],
        ),
        ("json", vec![br#"{"variant":1}"#.to_vec()]),
        ("struct:Unknown", vec![vec![], vec![0, 255, 128, 1]]),
        ("structschema", vec![b"int64 value;".to_vec()]),
        ("boolean[]", vec![vec![], vec![0, 1, 1]]),
        (
            "int64[]",
            vec![
                vec![],
                [i64::MIN, 9007199254740993, i64::MAX]
                    .into_iter()
                    .flat_map(i64::to_le_bytes)
                    .collect(),
            ],
        ),
        (
            "float[]",
            vec![
                vec![],
                [-0.0f32, f32::INFINITY, f32::NAN]
                    .into_iter()
                    .flat_map(f32::to_le_bytes)
                    .collect(),
            ],
        ),
        (
            "double[]",
            vec![
                vec![],
                [-0.0f64, f64::NEG_INFINITY, f64::NAN]
                    .into_iter()
                    .flat_map(f64::to_le_bytes)
                    .collect(),
            ],
        ),
        (
            "string[]",
            vec![strings(&[]), strings(&["", "a\0b", "世界"])],
        ),
    ];
    for (index, (kind, values)) in cases.iter().enumerate() {
        let entry = index as u32 + 1;
        start(&mut out, entry, &format!("/typed/{kind}"), kind);
        for value in values {
            record(&mut out, entry, 100, value);
        }
    }
    let hot = cases.len() as u32 + 1;
    start(&mut out, hot, "/hot", "int64");
    for index in 0..hot_samples {
        record(
            &mut out,
            hot,
            100 + index as u64 / 2,
            &(i64::from(variant) + index as i64).to_le_bytes(),
        );
    }
    let mut finish = vec![1];
    finish.extend(hot.to_le_bytes());
    record(&mut out, 0, 200, &finish);
    start(&mut out, hot, "/renamed", "double");
    record(&mut out, hot, 200, &f64::from(variant).to_le_bytes());
    for index in 0..cold_fields {
        let entry = hot + 1 + index as u32;
        start(&mut out, entry, &format!("/cold/{index}"), "double");
        record(&mut out, entry, 100, &(index as f64).to_le_bytes());
    }
    std::fs::write(path, out).unwrap();
}

fn strings(values: &[&str]) -> Vec<u8> {
    let mut bytes = (values.len() as u32).to_le_bytes().to_vec();
    for value in values {
        bytes.extend((value.len() as u32).to_le_bytes());
        bytes.extend(value.as_bytes());
    }
    bytes
}

fn start(out: &mut Vec<u8>, entry: u32, name: &str, kind: &str) {
    let mut payload = vec![0];
    payload.extend(entry.to_le_bytes());
    for value in [name, kind, ""] {
        payload.extend((value.len() as u32).to_le_bytes());
        payload.extend(value.as_bytes());
    }
    record(out, 0, 0, &payload);
}

fn record(out: &mut Vec<u8>, entry: u32, time: u64, payload: &[u8]) {
    out.push(0x7f);
    out.extend(entry.to_le_bytes());
    out.extend((payload.len() as u32).to_le_bytes());
    out.extend(time.to_le_bytes());
    out.extend(payload);
}
