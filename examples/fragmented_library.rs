//! Disposable populated fixture for lifecycle performance acceptance.
#[path = "../tests/common/throughput_fixture.rs"]
mod fixture;
use hawk_scope::core::{Control, Library, query::Limits};
use std::{path::PathBuf, time::Duration};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let root = PathBuf::from(
        std::env::args_os()
            .nth(1)
            .ok_or("Expected new fixture directory")?,
    );
    if root.exists() {
        return Err("Fixture directory must not exist".into());
    }
    let c = Control::new(Duration::from_secs(1800));
    let library = Library::open(&root)?;
    let robot = library.create_robot("Fragmented", 2026, None, &c)?;
    let input = root.with_extension("fixture.wpilog");
    if input.exists() {
        return Err("Fixture input path already exists".into());
    }
    const SOURCES: i64 = 128;
    const HOT: i64 = 65536;
    const PER_SOURCE: i64 = HOT + 42;
    for source in 0..SOURCES {
        fixture::throughput_fixture(&input, source as u32, 8, HOT as usize);
        let outcome = library.import(&input, &robot, &c)?;
        if outcome.observations != PER_SOURCE {
            return Err("Fixture source count differs".into());
        }
    }
    let mut pending = vec![root.join("data")];
    let mut parquet = 0;
    while let Some(path) = pending.pop() {
        for entry in std::fs::read_dir(path)? {
            let entry = entry?;
            if entry.file_type()?.is_dir() {
                pending.push(entry.path());
            } else if entry.path().extension().is_some_and(|e| e == "parquet")
                && entry.path().to_string_lossy().contains(&robot)
            {
                parquet += 1;
            }
        }
    }
    if parquet < SOURCES {
        return Err(format!("Expected at least 128 telemetry files, found {parquet}").into());
    }
    let total = PER_SOURCE * SOURCES;
    let expected_sum = SOURCES * HOT * (HOT - 1) / 2 + HOT * SOURCES * (SOURCES - 1) / 2;
    let result = library.query(
        &format!("SELECT count(*) FROM telemetry.robot_{robot}"),
        Limits::default(),
        &c,
    )?;
    let hot=library.query(&format!("SELECT sum(t.value_bigint) FROM telemetry.robot_{robot} t JOIN catalog.fields f ON f.id=t.field_id WHERE f.name='/hot'"),Limits::default(),&c)?;
    if result.rows[0][0] != total.to_string() || hot.rows[0][0] != expected_sum.to_string() {
        return Err("Fragmented fixture values differ".into());
    }
    println!(
        "{}",
        serde_json::json!({"library":root,"robot":robot,"sources":SOURCES,"observations":total,"telemetry_parquet_files":parquet,"hot_sum":expected_sum,"scope":"128 source files; does not represent the earlier 2308-file library"})
    );
    Ok(())
}
