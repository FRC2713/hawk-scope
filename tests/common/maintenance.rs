use std::process::Command;

pub fn cli(root: &std::path::Path) -> serde_json::Value {
    cli_timeout(root, "120")
}
pub fn cli_timeout(root: &std::path::Path, timeout: &str) -> serde_json::Value {
    let out = Command::new(env!("CARGO_BIN_EXE_hawk-scope"))
        .arg("--library")
        .arg(root)
        .args(["--timeout-seconds", timeout, "maintenance"])
        .output()
        .unwrap();
    serde_json::from_slice(&out.stdout).unwrap()
}
