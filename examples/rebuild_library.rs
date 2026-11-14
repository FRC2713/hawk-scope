mod recovery;
use hawk_scope::core::Control;
use std::{path::PathBuf, time::Duration};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let mut args = std::env::args_os().skip(1);
    let old = PathBuf::from(args.next().ok_or("Expected old library path")?);
    let replacement = PathBuf::from(args.next().ok_or("Expected replacement library path")?);
    let cutover = args.next().is_some_and(|s| s == "--cutover");
    let control = Control::new(Duration::from_secs(24 * 60 * 60));
    let outcome = recovery::rebuild(&old, &replacement, &control)?;
    println!("{}", serde_json::to_string_pretty(&outcome)?);
    if cutover {
        println!(
            "Original archive: {}",
            recovery::cutover(&old, &replacement)?.display()
        );
    }
    Ok(())
}

#[cfg(test)]
#[path = "../tests/common/fixture.rs"]
mod fixture;

#[cfg(test)]
mod tests {
    use super::*;
    use hawk_scope::core::Library;

    #[test]
    fn recovery_reconstructs_hoot_retained_filenames_and_run() {
        recover_hoot(true);
    }
    #[test]
    fn recovery_reconstructs_absolute_loose_hoot_filename() {
        recover_hoot(false);
    }
    fn recover_hoot(grouped: bool) {
        use hawk_scope::core::import::{ImportDestination, ImportOptions, ImportSelection};
        let temp = tempfile::tempdir().unwrap();
        let old = temp.path().join("old");
        let replacement = temp.path().join("replacement");
        let run = temp.path().join("run");
        std::fs::create_dir(&run).unwrap();
        let input = run.join("rio.hoot");
        std::fs::write(
            &input,
            include_bytes!("../tests/fixtures/synthetic-two-double.hoot"),
        )
        .unwrap();
        let c = Control::default();
        let library = Library::open(&old).unwrap();
        let robot = library.create_robot("Hoot", 2026, Some(2713), &c).unwrap();
        let result = library
            .import_selection_with_progress(
                &[input],
                &robot,
                ImportOptions::default(),
                &ImportSelection {
                    destination: ImportDestination::CreateSession {
                        label: "Run".into(),
                    },
                    run_directory: grouped.then_some(run),
                },
                &c,
                |_, _| Ok(()),
            )
            .unwrap();
        assert!(result.complete);
        assert_eq!(
            recovery::rebuild(&old, &replacement, &c).unwrap().sources,
            1
        );
        assert_eq!(
            recovery::rebuild(&old, &replacement, &c).unwrap().sources,
            1
        );
        let provenance = Library::open(replacement)
            .unwrap()
            .discover("source_provenance", None, &c)
            .unwrap();
        if grouped {
            assert_eq!(provenance.rows[0][5], "rio.hoot");
        } else {
            assert!(
                provenance.rows[0][5]
                    .as_str()
                    .unwrap()
                    .ends_with("rio.hoot")
            );
        }
        assert_eq!(provenance.rows[0][4].is_null(), !grouped);
    }

    #[test]
    fn recovery_resumes_and_preserves_original_archive() {
        let temp = tempfile::tempdir().unwrap();
        let old = temp.path().join("old");
        let replacement = temp.path().join("replacement");
        let log = temp.path().join("test.wpilog");
        fixture::fixture(&log, false);
        let c = Control::default();
        let library = Library::open(&old).unwrap();
        let robot = library.create_robot("Test", 2026, Some(2713), &c).unwrap();
        let imported = library.import(&log, &robot, &c).unwrap();
        let nested = old.join("replacement");
        assert!(recovery::rebuild(&old, &nested, &c).is_err());
        assert!(!nested.exists());
        assert_eq!(
            recovery::rebuild(&old, &replacement, &c).unwrap().sources,
            1
        );
        assert_eq!(
            recovery::rebuild(&old, &replacement, &c).unwrap().sources,
            1
        );
        let archive = recovery::cutover(&old, &replacement).unwrap();
        assert_eq!(
            std::fs::read(archive.join(format!("originals/{}.wpilog", imported.source_id)))
                .unwrap(),
            std::fs::read(&log).unwrap()
        );
        Library::open(&old)
            .unwrap()
            .discover("sources", None, &c)
            .unwrap();
        Library::open(&archive)
            .unwrap()
            .discover("sources", None, &c)
            .unwrap();
    }

    #[test]
    fn recovery_rejects_corrupt_original_before_creating_replacement() {
        let temp = tempfile::tempdir().unwrap();
        let old = temp.path().join("old");
        let replacement = temp.path().join("replacement");
        let log = temp.path().join("test.wpilog");
        fixture::fixture(&log, false);
        let c = Control::default();
        let library = Library::open(&old).unwrap();
        let robot = library.create_robot("Test", 2026, None, &c).unwrap();
        let imported = library.import(&log, &robot, &c).unwrap();
        std::fs::write(
            old.join(format!("originals/{}.wpilog", imported.source_id)),
            b"bad",
        )
        .unwrap();
        assert!(
            recovery::rebuild(&old, &replacement, &c)
                .unwrap_err()
                .message
                .contains("hash or length")
        );
        assert!(!replacement.exists());
        assert!(old.exists());
    }
}
