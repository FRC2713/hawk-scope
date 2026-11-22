//! Temporary story 3.17 criterion 11 measurement. Disposable libraries only.
//! Usage: epoch_measure LIBRARY SQL
//! Times opening and validating the library separately from the query.
use hawk_scope::core::{Control, Library, query::Limits};
use std::time::Instant;

fn main() {
    let args: Vec<String> = std::env::args().collect();
    let root = std::path::Path::new(&args[1]);
    assert!(
        root.components().any(|c| c.as_os_str() == "scratchpad"),
        "disposable libraries only"
    );
    let c = Control::default();
    let started = Instant::now();
    let library = Library::open(root).unwrap();
    let snapshot = library.snapshot(&c).unwrap();
    let open = started.elapsed();
    let started = Instant::now();
    let result = snapshot
        .execute(&args[2], Limits { rows: 1_000_000, bytes: 64 * 1024 * 1024 }, &c)
        .unwrap();
    let query = started.elapsed();
    println!(
        "MEASURE open_and_validate={:.3}s query={:.3}s rows={} complete={}",
        open.as_secs_f64(),
        query.as_secs_f64(),
        result.rows.len(),
        result.complete
    );
    for row in result.rows.iter().take(12) {
        println!("ROW {}", serde_json::to_string(row).unwrap());
    }
}
