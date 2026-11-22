use super::interpretation_core::{Control, Library, query::Limits};
use serde_json::Value;
use std::{path::Path, process::Command};

pub fn rows(l: &Library, sql: &str) -> Vec<Vec<Value>> {
    l.query(sql, Limits::default(), &Control::default())
        .unwrap()
        .rows
}
pub fn cli(l: &Path, args: &[&str]) -> Value {
    let out = Command::new(env!("CARGO_BIN_EXE_hawk-scope"))
        .arg("--library")
        .arg(l)
        .args(args)
        .output()
        .unwrap();
    serde_json::from_slice(&out.stdout)
        .unwrap_or_else(|_| panic!("{}", String::from_utf8_lossy(&out.stderr)))
}
