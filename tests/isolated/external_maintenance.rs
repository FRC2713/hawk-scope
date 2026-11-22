use crate::common;
use crate::common::native::Native;
use common::interpretation_fixture as fixture;
use hawk_scope::core::Library;
use serde_json::json;

#[test]
fn native_interrupt_requires_explicit_rollback_and_disconnect_releases_resources() {
    let _alone = crate::alone();
    let dir = tempfile::tempdir().unwrap();
    let library = Library::open(dir.path().join("library")).unwrap();
    library
        .create_robot("Robot", 2026, None, &fixture::control())
        .unwrap();
    let mut reader = Native::new(&library.root);
    reader.sql("BEGIN");
    assert_eq!(
        reader.sql("SELECT count(*) FROM catalog.robots"),
        json!([[1]])
    );
    assert_eq!(
        reader.request(json!({"action":"interrupt"})),
        json!({"interrupted":true,"rollback_performed":false})
    );
    reader.sql("ROLLBACK");
    assert_eq!(reader.sql("SELECT 42"), json!([[42]]));
    reader.sql("BEGIN");
    reader.sql("SELECT * FROM catalog.robots");
    reader.close(); // Connection close releases an uncommitted transaction too.
    library
        .create_robot("After", 2026, None, &fixture::control())
        .unwrap();
    let mut fresh = Native::new(&library.root);
    assert_eq!(
        fresh.sql("SELECT count(*) FROM catalog.robots"),
        json!([[2]])
    );
    fresh.close();
}
