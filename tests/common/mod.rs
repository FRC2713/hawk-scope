#![allow(dead_code)]
pub mod fixture;
#[allow(unused_imports)]
pub use fixture::fixture;
pub fn setup() -> (tempfile::TempDir, hawk_scope::core::Library, String) {
    let dir = tempfile::tempdir().unwrap();
    let library = hawk_scope::core::Library::open(dir.path()).unwrap();
    let robot = library
        .create_robot("Test", 2026, Some(2713), &Default::default())
        .unwrap();
    (dir, library, robot)
}

pub mod interpretation_fixture;

pub use hawk_scope::core as interpretation_core;
pub mod alignment_fixture;
pub mod query_consistency_fixture;

pub mod readable_consumer_fixture;

pub mod backup;
pub mod maintenance;
pub mod native;
pub mod publication;
pub mod throughput_fixture;
