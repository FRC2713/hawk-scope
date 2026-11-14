mod common;

use hawk_scope::core::{Control, import::ImportPhase};

#[test]
fn phase_counts_match_the_imported_bytes_fields_and_observations() {
    let (directory, library, robot) = common::setup();
    let input = directory.path().join("progress.wpilog");
    common::fixture(&input, false);
    let bytes = std::fs::metadata(&input).unwrap().len();
    let mut phases = Vec::new();
    let result = library
        .import_with_progress(&input, &robot, &Control::default(), |phase| {
            phases.push(phase);
            Ok(())
        })
        .unwrap();
    assert_eq!(result.observations, 6);
    assert!(phases.contains(&ImportPhase::Copying {
        bytes,
        total: bytes
    }));
    assert_eq!(
        phases
            .iter()
            .filter(|phase| **phase == ImportPhase::Reading)
            .count(),
        1
    );
    assert!(phases.contains(&ImportPhase::Decoding { observations: 6 }));
    assert!(phases.contains(&ImportPhase::CreatingFields {
        completed: 5,
        total: 5
    }));
    let written: Vec<_> = phases
        .iter()
        .filter_map(|phase| match phase {
            ImportPhase::WritingRows { completed, total } => {
                assert_eq!(*total, 6);
                Some(*completed)
            }
            _ => None,
        })
        .collect();
    assert_eq!(written.last(), Some(&6));
    assert!(written.windows(2).all(|pair| pair[0] <= pair[1]));
    assert_eq!(phases.last(), Some(&ImportPhase::BeforeCommit));
    assert_eq!(
        library
            .discover("sources", None, &Control::default())
            .unwrap()
            .rows
            .len(),
        1
    );
}

#[test]
fn cancelling_during_row_progress_does_not_publish_a_source() {
    let (directory, library, robot) = common::setup();
    let input = directory.path().join("cancel.wpilog");
    common::fixture(&input, false);
    let control = Control::default();
    let result = library.import_with_progress(&input, &robot, &control, |phase| {
        if matches!(phase, ImportPhase::WritingRows { completed: 1.., .. }) {
            control.cancel();
        }
        Ok(())
    });
    assert_eq!(result.unwrap_err().code, "cancelled");
    assert!(
        library
            .discover("sources", None, &Control::default())
            .unwrap()
            .rows
            .is_empty()
    );
}

#[test]
fn terminal_updates_report_each_file_without_reversing_a_commit() {
    use hawk_scope::core::{
        Error,
        import::{ImportFileOutcome, ImportOptions},
    };
    let (directory, library, robot) = common::setup();
    let input = directory.path().join("good.wpilog");
    common::fixture(&input, false);
    let mut terminal = Vec::new();
    let result = library.import_batch_with_progress(
        &[input, directory.path().join("missing.wpilog")],
        &robot,
        ImportOptions::default(),
        &Control::default(),
        |index, phase| {
            if matches!(
                phase,
                ImportPhase::Completed | ImportPhase::Failed | ImportPhase::NotAttempted
            ) {
                terminal.push((index, phase));
                return Err(Error::new("observer", "The UI stopped listening"));
            }
            Ok(())
        },
    );
    assert!(!result.complete);
    assert!(matches!(
        result.files[0].outcome,
        ImportFileOutcome::Completed { .. }
    ));
    assert!(matches!(
        result.files[1].outcome,
        ImportFileOutcome::Failed { .. }
    ));
    assert_eq!(
        terminal,
        vec![(0, ImportPhase::Completed), (1, ImportPhase::Failed)]
    );
    assert_eq!(
        library
            .discover("sources", None, &Control::default())
            .unwrap()
            .rows
            .len(),
        1
    );
}
