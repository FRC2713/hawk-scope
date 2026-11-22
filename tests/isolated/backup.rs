use crate::common::backup::{cli, rows};
use hawk_scope::core::{Control, Library, query::Limits};

#[test]
fn cancellation_and_competing_writer_leave_reader_and_recovery_point_intact() {
    let _alone = crate::alone();
    let parent = tempfile::tempdir().unwrap();
    let l = Library::open(parent.path().join("source")).unwrap();
    let c = Control::default();
    l.create_robot("Before", 2026, None, &c).unwrap();
    let snapshot = l.snapshot(&c).unwrap();
    let archive = parent.path().join("backup");
    let cancel = Control::default();
    assert_eq!(
        l.backup_with_progress(&archive, &cancel, || {
            cancel.cancel();
            Ok(())
        })
        .unwrap_err()
        .code,
        "cancelled"
    );
    assert!(!archive.exists());
    let mut attempted = false;
    l.backup_with_progress(&archive, &c, || {
        if !attempted {
            attempted = true;
            let result = cli(
                &l.root,
                &[
                    "--timeout-seconds",
                    "1",
                    "robot",
                    "create",
                    "--name",
                    "Blocked",
                    "--season",
                    "2026",
                ],
            );
            assert_eq!(result["ok"], false, "{result}");
        }
        Ok(())
    })
    .unwrap();
    assert!(attempted);
    let target = parent.path().join("restored");
    let cancel = Control::default();
    assert_eq!(
        Library::restore_with_progress(&archive, &target, &cancel, || {
            cancel.cancel();
            Ok(())
        })
        .unwrap_err()
        .code,
        "cancelled"
    );
    assert!(!target.exists());
    Library::restore(&archive, &target, &c).unwrap();
    assert_eq!(
        rows(
            &Library::open(target).unwrap(),
            "SELECT name FROM catalog.robots"
        )[0][0],
        "Before"
    );
    assert_eq!(
        snapshot
            .execute("SELECT name FROM catalog.robots", Limits::default(), &c)
            .unwrap()
            .rows[0][0],
        "Before"
    );
}
