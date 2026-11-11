#![allow(dead_code)]
pub fn fixture(path: &std::path::Path, changed: bool) {
    let mut bytes = b"WPILOG\x00\x01\x00\x00\x00\x00".to_vec();
    fn record(out: &mut Vec<u8>, entry: u32, time: u64, payload: &[u8]) {
        out.push(0x7f);
        out.extend(entry.to_le_bytes());
        out.extend((payload.len() as u32).to_le_bytes());
        out.extend(time.to_le_bytes());
        out.extend(payload);
    }
    fn start(out: &mut Vec<u8>, entry: u32, name: &str, kind: &str) {
        let mut p = vec![0];
        p.extend(entry.to_le_bytes());
        for s in [name, kind, ""] {
            p.extend((s.len() as u32).to_le_bytes());
            p.extend(s.as_bytes());
        }
        record(out, 0, 0, &p);
    }
    start(&mut bytes, 1, "/value", "int64");
    record(&mut bytes, 1, 10, &9007199254740993i64.to_le_bytes());
    record(
        &mut bytes,
        1,
        10,
        &(if changed { 43i64 } else { 42i64 }).to_le_bytes(),
    );
    start(&mut bytes, 2, "/array", "int64[]");
    let mut p = Vec::new();
    p.extend(1i64.to_le_bytes());
    p.extend(i64::MAX.to_le_bytes());
    record(&mut bytes, 2, 11, &p);
    start(&mut bytes, 3, "/opaque", "struct:Missing");
    record(&mut bytes, 3, 12, &[0, 255, 1]);
    start(&mut bytes, 4, "/.schema/Example", "structschema");
    record(&mut bytes, 4, 12, b"int64 value;");
    let mut finish = vec![1];
    finish.extend(1u32.to_le_bytes());
    record(&mut bytes, 0, 13, &finish);
    start(&mut bytes, 1, "/reused", "double");
    record(&mut bytes, 1, 14, &1.5f64.to_le_bytes());
    bytes.extend([0x7f, 1, 0]); // supported incomplete tail
    std::fs::write(path, bytes).unwrap();
}
pub fn setup() -> (tempfile::TempDir, hawk_scope::core::Library, String) {
    let dir = tempfile::tempdir().unwrap();
    let library = hawk_scope::core::Library::open(dir.path()).unwrap();
    let robot = library
        .create_robot("Test", 2026, Some(2713), &Default::default())
        .unwrap();
    (dir, library, robot)
}
