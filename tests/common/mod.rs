#![allow(dead_code)]
pub mod fixture;
pub use fixture::fixture;
pub fn setup() -> (tempfile::TempDir, hawk_scope::core::Library, String) {
    let dir = tempfile::tempdir().unwrap();
    let library = hawk_scope::core::Library::open(dir.path()).unwrap();
    let robot = library
        .create_robot("Test", 2026, Some(2713), &Default::default())
        .unwrap();
    (dir, library, robot)
}
