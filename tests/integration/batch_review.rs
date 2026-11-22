use crate::common;
use hawk_scope::core::{
    Control, Error, Library,
    import::{
        ImportDestination, ImportFileOutcome, ImportPhase,
        review::{ImportBatchRequest, ImportGroupRequest, ReviewState},
    },
};
use std::path::PathBuf;

fn group(path: PathBuf, robot: &str) -> ImportGroupRequest {
    ImportGroupRequest {
        inputs: vec![path],
        robot_id: robot.into(),
        ..Default::default()
    }
}
fn completed(
    file: &hawk_scope::core::import::ImportFileResult,
) -> &hawk_scope::core::import::ImportOutcome {
    match &file.outcome {
        ImportFileOutcome::Completed { data } => data,
        other => panic!("{other:?}"),
    }
}

#[test]
fn mixed_review_is_nonpublishing_and_never_assigns_unresolved_inputs() {
    let (dir, library, robot) = common::setup();
    let c = Control::default();
    let log = dir.path().join("input.wpilog");
    common::fixture(&log, false);
    let hoot = dir.path().join("loose.hoot");
    std::fs::write(
        &hoot,
        include_bytes!("../fixtures/synthetic-two-double.hoot"),
    )
    .unwrap();
    let run = dir.path().join("declared-run");
    std::fs::create_dir(&run).unwrap();
    std::fs::write(
        run.join("bus.hoot"),
        include_bytes!("../fixtures/synthetic-two-double.hoot"),
    )
    .unwrap();
    let request = ImportBatchRequest {
        groups: vec![
            group(log, &robot),
            group(hoot, &robot),
            ImportGroupRequest {
                run_directory: Some(run),
                robot_id: robot.clone(),
                destination: Some(ImportDestination::CreateSession {
                    label: "Run".into(),
                }),
                ..Default::default()
            },
            group(dir.path().join("unsupported.txt"), &robot),
            group(dir.path().join("missing.wpilog"), &robot),
        ],
    };
    let review = library.review_batch(&request, &c).unwrap();
    assert!(review.groups[1].files[0].evidence.as_ref().unwrap()["header_evidence"].is_object());
    assert_eq!(
        review.groups.iter().map(|g| g.state).collect::<Vec<_>>(),
        [
            ReviewState::Ready,
            ReviewState::Decision,
            ReviewState::Ready,
            ReviewState::Excluded,
            ReviewState::Excluded
        ]
    );
    assert!(
        library
            .discover("sources", None, &c)
            .unwrap()
            .rows
            .is_empty()
    );
    let result = library.execute_reviewed_batch_with_progress(&request, &c, |_, _| Ok(()));
    assert_eq!(result.files.len(), 5);
    completed(&result.files[0]);
    assert!(
        matches!(&result.files[1].outcome, ImportFileOutcome::NotAttempted {error} if error.code=="required_choice")
    );
    completed(&result.files[2]);
    assert_eq!(library.discover("sources", None, &c).unwrap().rows.len(), 2);
}

#[test]
fn failure_cancel_reopen_and_retry_preserve_all_file_outcomes() {
    let (dir, library, robot) = common::setup();
    let paths: Vec<_> = (0..4)
        .map(|i| dir.path().join(format!("{i}.wpilog")))
        .collect();
    for path in &paths {
        common::fixture(path, false);
    }
    std::fs::write(&paths[1], b"broken").unwrap();
    // Distinct bytes prevent the cancellation candidate from being a duplicate.
    common::fixture(&paths[2], true);
    let request = ImportBatchRequest {
        groups: paths.iter().map(|p| group(p.clone(), &robot)).collect(),
    };
    let c = Control::default();
    let batch = library.execute_reviewed_batch_with_progress(&request, &c, |index, phase| {
        if index == 2 && phase == ImportPhase::Prepared {
            c.cancel();
        }
        Ok(())
    });
    let source = completed(&batch.files[0]).source_id.clone();
    assert!(
        matches!(&batch.files[1].outcome, ImportFileOutcome::Failed {error} if error.code=="decode")
    );
    assert!(
        matches!(&batch.files[2].outcome, ImportFileOutcome::Failed {error} if error.code=="cancelled")
    );
    assert!(
        matches!(&batch.files[3].outcome, ImportFileOutcome::NotAttempted {error} if error.code=="cancelled")
    );
    let reopened = Library::open(dir.path()).unwrap();
    let c = Control::default();
    assert_eq!(
        reopened.discover("sources", None, &c).unwrap().rows.len(),
        1
    );
    common::fixture(&paths[1], false);
    let retry = reopened.execute_reviewed_batch_with_progress(&request, &c, |_, _| Ok(()));
    assert!(retry.complete);
    assert_eq!(completed(&retry.files[0]).source_id, source);
    assert_eq!(completed(&retry.files[0]).status, "duplicate_skipped");
}

#[test]
fn ownership_is_rechecked_and_permission_is_bound_to_its_target() {
    let (dir, library, robot) = common::setup();
    let c = Control::default();
    let other = library.create_robot("Other", 2026, None, &c).unwrap();
    let path = dir.path().join("input.wpilog");
    common::fixture(&path, false);
    let mut request = ImportBatchRequest {
        groups: vec![group(path.clone(), &other)],
    };
    assert_eq!(
        library.review_batch(&request, &c).unwrap().groups[0].state,
        ReviewState::Ready
    );
    library.import(&path, &robot, &c).unwrap();
    let result = library.execute_reviewed_batch_with_progress(&request, &c, |_, _| Ok(()));
    assert!(
        matches!(&result.files[0].outcome, ImportFileOutcome::NotAttempted {error} if error.code=="required_choice")
    );
    request.groups[0].allow_additional_robot_for = Some(robot.clone());
    assert_eq!(
        library.review_batch(&request, &c).unwrap().groups[0].state,
        ReviewState::Decision
    );
    request.groups[0].allow_additional_robot_for = Some(other.clone());
    let result = library.execute_reviewed_batch_with_progress(&request, &c, |_, _| Ok(()));
    assert_eq!(completed(&result.files[0]).robot_id, other);
}

#[test]
fn uncertain_publication_stops_later_groups_without_losing_successes() {
    let (dir, library, robot) = common::setup();
    let paths: Vec<_> = (0..3)
        .map(|i| dir.path().join(format!("{i}.wpilog")))
        .collect();
    for (i, path) in paths.iter().enumerate() {
        common::fixture(path, i == 1);
    }
    let request = ImportBatchRequest {
        groups: paths.into_iter().map(|p| group(p, &robot)).collect(),
    };
    let result =
        library.execute_reviewed_batch_with_progress(&request, &Control::default(), |i, phase| {
            if i == 1 && phase == ImportPhase::BeforeCommit {
                Err(Error::new("indeterminate", "injected uncertain outcome"))
            } else {
                Ok(())
            }
        });
    completed(&result.files[0]);
    assert!(
        matches!(&result.files[1].outcome, ImportFileOutcome::Failed {error} if error.code=="indeterminate")
    );
    assert!(
        matches!(&result.files[2].outcome, ImportFileOutcome::NotAttempted {error} if error.code=="indeterminate")
    );
}

#[test]
fn declared_run_retry_recovers_anchor_and_loose_replay_stays_separate() {
    let (dir, library, robot) = common::setup();
    let c = Control::default();
    let run = dir.path().join("run");
    std::fs::create_dir(&run).unwrap();
    let first = run.join("a.hoot");
    let anchor = run.join("z.hoot");
    let bytes = include_bytes!("../fixtures/synthetic-two-double.hoot");
    std::fs::write(&first, b"invalid").unwrap();
    std::fs::write(&anchor, bytes).unwrap();
    let request = ImportBatchRequest {
        groups: vec![ImportGroupRequest {
            run_directory: Some(run),
            robot_id: robot.clone(),
            destination: Some(ImportDestination::CreateSession {
                label: "Run".into(),
            }),
            ..Default::default()
        }],
    };
    let result = library.execute_reviewed_batch_with_progress(&request, &c, |_, _| Ok(()));
    assert!(matches!(
        result.files[0].outcome,
        ImportFileOutcome::Failed { .. }
    ));
    completed(&result.files[1]);
    let before = library.discover("recordings", None, &c).unwrap().rows;
    let mut repaired = bytes.to_vec();
    repaired[0] = b'X';
    std::fs::write(first, &repaired).unwrap();
    assert!(
        library
            .execute_reviewed_batch_with_progress(&request, &c, |_, _| Ok(()))
            .complete
    );
    assert_eq!(
        library.discover("recordings", None, &c).unwrap().rows,
        before
    );
    let replay = dir.path().join("replay.hoot");
    repaired[0] = b'Y';
    std::fs::write(&replay, repaired).unwrap();
    let request = ImportBatchRequest {
        groups: vec![ImportGroupRequest {
            destination: Some(ImportDestination::AttachSession {
                session_id: before[0][1].as_str().unwrap().into(),
            }),
            ..group(replay, &robot)
        }],
    };
    assert!(
        library
            .execute_reviewed_batch_with_progress(&request, &c, |_, _| Ok(()))
            .complete
    );
    assert_eq!(
        library.discover("recordings", None, &c).unwrap().rows.len(),
        2
    );
    assert_eq!(
        library.discover("sessions", None, &c).unwrap().rows.len(),
        1
    );
}

#[test]
fn empty_group_is_rejected_instead_of_reporting_success() {
    let (_dir, library, robot) = common::setup();
    let request = ImportBatchRequest {
        groups: vec![ImportGroupRequest {
            robot_id: robot,
            ..Default::default()
        }],
    };
    assert_eq!(
        library
            .review_batch(&request, &Control::default())
            .unwrap_err()
            .code,
        "invalid_arguments"
    );
    assert!(
        !library
            .execute_reviewed_batch_with_progress(&request, &Control::default(), |_, _| Ok(()))
            .complete
    );
}

#[test]
fn explicit_exclusion_does_not_read_missing_content_or_header() {
    let (dir, library, robot) = common::setup();
    let missing = dir.path().join("never-open.hoot");
    let request = ImportBatchRequest {
        groups: vec![ImportGroupRequest {
            excluded: true,
            ..group(missing.clone(), &robot)
        }],
    };
    let review = library.review_batch(&request, &Control::default()).unwrap();
    let excluded = &review.groups[0];
    assert_eq!(excluded.state, ReviewState::Excluded);
    assert_eq!(excluded.files[0].path, missing);
    assert!(excluded.files[0].evidence.is_none());
    assert!(excluded.files[0].owners.is_empty());
    assert!(excluded.reasons.is_empty());
}

#[test]
fn pending_identical_bytes_require_permission_before_publication() {
    let (dir, library, robot) = common::setup();
    let c = Control::default();
    let other = library.create_robot("Other", 2026, None, &c).unwrap();
    let path = dir.path().join("pending.wpilog");
    common::fixture(&path, false);
    let mut request = ImportBatchRequest {
        groups: vec![group(path.clone(), &robot), group(path, &other)],
    };
    let review = library.review_batch(&request, &c).unwrap();
    assert_eq!(review.groups[1].state, ReviewState::Decision);
    assert!(
        library
            .discover("sources", None, &c)
            .unwrap()
            .rows
            .is_empty()
    );
    request.groups[1].allow_additional_robot_for = Some(other);
    assert_eq!(
        library.review_batch(&request, &c).unwrap().groups[1].state,
        ReviewState::Ready
    );
}

#[test]
fn invalid_sibling_groups_do_not_claim_pending_content_ownership() {
    let (dir, library, robot) = common::setup();
    let c = Control::default();
    let other = library.create_robot("Other", 2026, None, &c).unwrap();
    let path = dir.path().join("pending.wpilog");
    common::fixture(&path, false);
    let mut unavailable = group(path.clone(), &other);
    unavailable.inputs.push(dir.path().join("missing.wpilog"));
    let request = ImportBatchRequest {
        groups: vec![
            group(path.clone(), &robot),
            group(path.clone(), "missing-robot"),
            ImportGroupRequest {
                destination: Some(ImportDestination::AttachSession {
                    session_id: "missing-session".into(),
                }),
                ..group(path.clone(), &other)
            },
            unavailable,
            ImportGroupRequest {
                excluded: true,
                ..group(path, &other)
            },
        ],
    };
    let review = library.review_batch(&request, &c).unwrap();
    assert_eq!(review.groups[0].state, ReviewState::Ready);
    assert!(review.groups[0].files[0].owners.is_empty());
    let result = library.execute_reviewed_batch_with_progress(&request, &c, |_, _| Ok(()));
    assert_eq!(completed(&result.files[0]).robot_id, robot);
    assert_eq!(library.discover("sources", None, &c).unwrap().rows.len(), 1);
}

#[test]
fn publication_lock_rechecks_ownership_created_after_whole_batch_review() {
    let (dir, library, robot) = common::setup();
    let c = Control::default();
    let other = library.create_robot("Other", 2026, None, &c).unwrap();
    let path = dir.path().join("race.wpilog");
    common::fixture(&path, false);
    let request = ImportBatchRequest {
        groups: vec![group(path.clone(), &robot)],
    };
    let mut published = false;
    let result = library.execute_reviewed_batch_with_progress(&request, &c, |_, phase| {
        if phase == ImportPhase::Prepared {
            // Prepared is before the publication writer lock: model a second
            // client winning ownership after review but before our final check.
            library.import(&path, &other, &c)?;
            published = true;
        }
        Ok(())
    });
    assert!(published);
    assert!(
        matches!(&result.files[0].outcome, ImportFileOutcome::Failed { error } if error.code == "required_choice")
    );
    assert!(
        library
            .discover("sources", Some(&robot), &c)
            .unwrap()
            .rows
            .is_empty()
    );
    assert_eq!(
        library
            .discover("sources", Some(&other), &c)
            .unwrap()
            .rows
            .len(),
        1
    );
}

#[test]
fn explicitly_excluded_run_is_not_expanded_and_nonregular_input_is_rejected() {
    let (dir, library, robot) = common::setup();
    let run = dir.path().join("run");
    std::fs::create_dir(&run).unwrap();
    hoot_file(&run.join("hidden.hoot"), b'A');
    let nonregular = dir.path().join("directory.hoot");
    std::fs::create_dir(&nonregular).unwrap();
    let request = ImportBatchRequest {
        groups: vec![
            ImportGroupRequest {
                run_directory: Some(run.clone()),
                excluded: true,
                robot_id: robot.clone(),
                ..Default::default()
            },
            ImportGroupRequest {
                destination: Some(ImportDestination::CreateSession {
                    label: "Invalid".into(),
                }),
                ..group(nonregular, &robot)
            },
        ],
    };
    let review = library.review_batch(&request, &Control::default()).unwrap();
    assert_eq!(review.groups[0].state, ReviewState::Excluded);
    assert!(review.groups[0].request.inputs.is_empty());
    assert_eq!(review.groups[1].state, ReviewState::Excluded);
}

fn hoot_file(path: &std::path::Path, marker: u8) {
    let mut bytes = include_bytes!("../fixtures/synthetic-two-double.hoot").to_vec();
    bytes[0] = marker;
    std::fs::write(path, bytes).unwrap();
}

#[test]
fn frozen_run_membership_excludes_files_added_after_review() {
    let (dir, library, robot) = common::setup();
    let c = Control::default();
    let run = dir.path().join("run");
    std::fs::create_dir(&run).unwrap();
    let original = run.join("original.hoot");
    hoot_file(&original, b'A');
    let request = ImportBatchRequest {
        groups: vec![ImportGroupRequest {
            run_directory: Some(run.clone()),
            robot_id: robot,
            destination: Some(ImportDestination::CreateSession {
                label: "Frozen run".into(),
            }),
            ..Default::default()
        }],
    };
    let reviewed = library.review_batch(&request, &c).unwrap();
    let frozen = ImportBatchRequest {
        groups: reviewed.groups.into_iter().map(|g| g.request).collect(),
    };
    hoot_file(&run.join("added.hoot"), b'B');
    let refreshed = library.review_batch(&frozen, &c).unwrap();
    assert_eq!(refreshed.groups[0].files.len(), 1);
    let result = library.execute_reviewed_batch_with_progress(&frozen, &c, |_, _| Ok(()));
    assert!(result.complete);
    assert_eq!(result.files.len(), 1);
    assert_eq!(result.files[0].path, original);
    assert_eq!(library.discover("sources", None, &c).unwrap().rows.len(), 1);
}

#[test]
fn loose_group_retry_requires_explicit_attachment_before_repaired_first_file() {
    let (dir, library, robot) = common::setup();
    let c = Control::default();
    let first = dir.path().join("first.hoot");
    let anchor = dir.path().join("anchor.hoot");
    std::fs::write(&first, b"broken").unwrap();
    hoot_file(&anchor, b'A');
    let mut request = ImportBatchRequest {
        groups: vec![ImportGroupRequest {
            inputs: vec![first.clone(), anchor],
            robot_id: robot,
            destination: Some(ImportDestination::CreateSession {
                label: "Loose group".into(),
            }),
            ..Default::default()
        }],
    };
    let initial = library.execute_reviewed_batch_with_progress(&request, &c, |_, _| Ok(()));
    assert!(matches!(
        initial.files[0].outcome,
        ImportFileOutcome::Failed { .. }
    ));
    let source = completed(&initial.files[1]).source_id.clone();
    let sessions = library.discover("sessions", None, &c).unwrap().rows;
    assert_eq!(sessions.len(), 1);
    hoot_file(&first, b'B');
    let reopened = Library::open(dir.path()).unwrap();
    let review = reopened.review_batch(&request, &c).unwrap();
    assert_eq!(review.groups[0].state, ReviewState::Decision);
    let session = sessions[0][0].as_str().unwrap();
    assert!(
        review.groups[0]
            .reasons
            .iter()
            .any(|reason| reason.contains(session))
    );
    let unresolved = reopened.execute_reviewed_batch_with_progress(&request, &c, |_, _| Ok(()));
    assert!(!unresolved.complete);
    assert_eq!(
        reopened.discover("sources", None, &c).unwrap().rows.len(),
        1
    );
    request.groups[0].destination = Some(ImportDestination::AttachSession {
        session_id: session.into(),
    });
    let retry = reopened.execute_reviewed_batch_with_progress(&request, &c, |_, _| Ok(()));
    assert!(retry.complete, "{retry:?}");
    assert_eq!(completed(&retry.files[1]).source_id, source);
    let after = reopened.discover("sessions", None, &c).unwrap().rows;
    assert_eq!(after.len(), 1);
    assert_eq!(after[0][0], sessions[0][0]);
    let recordings = reopened.discover("recordings", None, &c).unwrap().rows;
    assert_eq!(recordings.len(), 2);
    assert_eq!(recordings[0][1], recordings[1][1]);
    assert_ne!(recordings[0][0], recordings[1][0]);
}

#[test]
fn loose_group_rejects_conflicting_committed_session_anchors() {
    let (dir, library, robot) = common::setup();
    let c = Control::default();
    let paths: Vec<_> = (0..3)
        .map(|i| dir.path().join(format!("{i}.hoot")))
        .collect();
    for (i, path) in paths.iter().enumerate() {
        hoot_file(path, b'A' + i as u8);
    }
    for path in &paths[..2] {
        let request = ImportBatchRequest {
            groups: vec![ImportGroupRequest {
                destination: Some(ImportDestination::CreateSession {
                    label: "Same label".into(),
                }),
                ..group(path.clone(), &robot)
            }],
        };
        assert!(
            library
                .execute_reviewed_batch_with_progress(&request, &c, |_, _| Ok(()))
                .complete
        );
    }
    let mut request = ImportBatchRequest {
        groups: vec![ImportGroupRequest {
            inputs: paths[..2].to_vec(),
            robot_id: robot,
            destination: Some(ImportDestination::CreateSession {
                label: "Same label".into(),
            }),
            ..Default::default()
        }],
    };
    let duplicates = library.execute_reviewed_batch_with_progress(&request, &c, |_, _| Ok(()));
    assert!(duplicates.complete);
    assert!(
        duplicates
            .files
            .iter()
            .all(|file| completed(file).status == "duplicate_skipped")
    );
    request.groups[0].inputs.push(paths[2].clone());
    let review = library.review_batch(&request, &c).unwrap();
    assert_eq!(review.groups[0].state, ReviewState::Decision);
    for session in library.discover("sessions", None, &c).unwrap().rows {
        assert!(
            review.groups[0]
                .reasons
                .iter()
                .any(|reason| reason.contains(session[0].as_str().unwrap()))
        );
    }
    let result = library.execute_reviewed_batch_with_progress(&request, &c, |_, _| Ok(()));
    assert!(!result.complete);
    assert_eq!(library.discover("sources", None, &c).unwrap().rows.len(), 2);
    assert_eq!(
        library.discover("sessions", None, &c).unwrap().rows.len(),
        2
    );
}

#[test]
fn cancelled_review_preserves_frozen_membership_without_discovering_new_files() {
    let (dir, library, robot) = common::setup();
    let run = dir.path().join("run");
    std::fs::create_dir(&run).unwrap();
    let paths = vec![run.join("a.hoot"), run.join("b.hoot")];
    for path in &paths {
        hoot_file(path, b'A');
    }
    let request = ImportBatchRequest {
        groups: vec![ImportGroupRequest {
            run_directory: Some(run.clone()),
            robot_id: robot,
            destination: Some(ImportDestination::CreateSession {
                label: "Run".into(),
            }),
            ..Default::default()
        }],
    };
    let c = Control::default();
    let frozen = ImportBatchRequest {
        groups: library
            .review_batch(&request, &c)
            .unwrap()
            .groups
            .into_iter()
            .map(|g| g.request)
            .collect(),
    };
    c.cancel();
    let result = library.execute_reviewed_batch_with_progress(&frozen, &c, assert_no_import_work);
    assert!(!result.complete);
    assert_eq!(
        result
            .files
            .iter()
            .map(|f| f.path.clone())
            .collect::<Vec<_>>(),
        paths
    );
    assert!(result.files.iter().all(|f| matches!(&f.outcome, ImportFileOutcome::NotAttempted { error } if error.code == "cancelled")));
    let undiscovered =
        library.execute_reviewed_batch_with_progress(&request, &c, assert_no_import_work);
    assert_eq!(undiscovered.files.len(), 1);
    assert_eq!(undiscovered.files[0].path, run);
}

#[test]
#[cfg(any(unix, windows))]
fn review_serializes_native_paths_without_substituting_executable_paths() {
    let (_dir, library, robot) = common::setup();
    #[cfg(windows)]
    let path = {
        use std::os::windows::ffi::OsStringExt;
        PathBuf::from(std::ffi::OsString::from_wide(&[0xd800]))
    };
    #[cfg(unix)]
    let path = {
        use std::os::unix::ffi::OsStringExt;
        PathBuf::from(std::ffi::OsString::from_vec(vec![0x80]))
    };
    let request = ImportBatchRequest {
        groups: vec![ImportGroupRequest {
            excluded: true,
            ..group(path.clone(), &robot)
        }],
    };
    let review = library.review_batch(&request, &Control::default()).unwrap();
    let json = serde_json::to_value(review).unwrap();
    let decoded: ImportGroupRequest =
        serde_json::from_value(json["groups"][0]["request"].clone()).unwrap();
    assert_eq!(decoded.inputs, vec![path]);
}

#[test]
fn empty_reviewed_run_stays_empty_after_manifest_round_trip() {
    let (dir, library, robot) = common::setup();
    let run = dir.path().join("empty");
    std::fs::create_dir(&run).unwrap();
    let c = Control::default();
    let review = library
        .review_batch(
            &ImportBatchRequest {
                groups: vec![ImportGroupRequest {
                    run_directory: Some(run.clone()),
                    robot_id: robot,
                    destination: Some(ImportDestination::CreateSession {
                        label: "Empty".into(),
                    }),
                    ..Default::default()
                }],
            },
            &c,
        )
        .unwrap();
    assert!(review.groups[0].request.run_expanded);
    let request: ImportBatchRequest =
        serde_json::from_value(serde_json::json!({"groups": [review.groups[0].request]})).unwrap();
    hoot_file(&run.join("late.hoot"), b'X');
    assert!(
        library.review_batch(&request, &c).unwrap().groups[0]
            .request
            .inputs
            .is_empty()
    );
    let result = library.execute_reviewed_batch_with_progress(&request, &c, assert_no_import_work);
    assert!(!result.complete);
    assert!(
        library
            .discover("sources", None, &c)
            .unwrap()
            .rows
            .is_empty()
    );
}

#[test]
fn run_anchor_conflict_is_a_review_decision_and_same_session_retry_is_ready() {
    let (dir, library, robot) = common::setup();
    let c = Control::default();
    let run = dir.path().join("run");
    std::fs::create_dir(&run).unwrap();
    let anchor = run.join("anchor.hoot");
    hoot_file(&anchor, b'A');
    let request = ImportBatchRequest {
        groups: vec![ImportGroupRequest {
            inputs: vec![anchor.clone()],
            run_directory: Some(run.clone()),
            robot_id: robot.clone(),
            destination: Some(ImportDestination::CreateSession { label: "A".into() }),
            ..Default::default()
        }],
    };
    let first = library.execute_reviewed_batch_with_progress(&request, &c, |_, _| Ok(()));
    assert!(first.complete);
    let session_a = library.discover("sessions", None, &c).unwrap().rows[0][0]
        .as_str()
        .unwrap()
        .to_owned();
    let other = dir.path().join("other.wpilog");
    common::fixture(&other, false);
    let second = library.execute_reviewed_batch_with_progress(
        &ImportBatchRequest {
            groups: vec![group(other, &robot)],
        },
        &c,
        |_, _| Ok(()),
    );
    assert!(second.complete);
    let session_b = library
        .discover("sessions", None, &c)
        .unwrap()
        .rows
        .into_iter()
        .find(|r| r[0] != session_a)
        .unwrap()[0]
        .as_str()
        .unwrap()
        .to_owned();
    let late = run.join("late.hoot");
    hoot_file(&late, b'B');
    let mut request = request;
    request.groups[0].inputs.push(late);
    request.groups[0].destination = Some(ImportDestination::AttachSession {
        session_id: session_b,
    });
    let review = library.review_batch(&request, &c).unwrap();
    assert_eq!(review.groups[0].state, ReviewState::Decision);
    assert!(
        review.groups[0]
            .reasons
            .iter()
            .any(|r| r.contains("another session"))
    );
    let blocked = library.execute_reviewed_batch_with_progress(&request, &c, assert_no_import_work);
    assert!(!blocked.complete);
    assert_eq!(library.discover("sources", None, &c).unwrap().rows.len(), 2);
    request.groups[0].destination = Some(ImportDestination::AttachSession {
        session_id: session_a,
    });
    assert_eq!(
        library.review_batch(&request, &c).unwrap().groups[0].state,
        ReviewState::Ready
    );
    assert!(
        library
            .execute_reviewed_batch_with_progress(&request, &c, |_, _| Ok(()))
            .complete
    );
}

#[test]
fn repeated_path_failures_identify_each_requested_robot() {
    let (dir, library, robot) = common::setup();
    let c = Control::default();
    let other = library.create_robot("Other", 2026, None, &c).unwrap();
    let path = dir.path().join("broken.wpilog");
    common::fixture(&path, false);
    let groups = [&robot, &other]
        .into_iter()
        .map(|robot| ImportGroupRequest {
            allow_additional_robot_for: Some(robot.clone()),
            ..group(path.clone(), robot)
        })
        .collect();
    let result = library.execute_reviewed_batch_with_progress(
        &ImportBatchRequest { groups },
        &c,
        |_, phase| {
            if phase == ImportPhase::Prepared {
                let mut error = Error::new("test_failure", "Injected failure");
                error.details = Some(serde_json::json!({"retained_diagnostic": "evidence"}));
                return Err(error);
            }
            Ok(())
        },
    );
    assert_eq!(result.files.len(), 2);
    for (index, file) in result.files.iter().enumerate() {
        let ImportFileOutcome::Failed { error } = &file.outcome else {
            panic!("{file:?}")
        };
        let details = error.details.as_ref().unwrap();
        assert_eq!(details["retained_diagnostic"], "evidence");
        assert_eq!(details["group_index"], index);
        assert_eq!(details["requested_robot"], [&robot, &other][index].as_str());
    }
}

#[test]
fn failed_run_traversal_can_recover_on_refresh() {
    let (dir, library, robot) = common::setup();
    let c = Control::default();
    let run = dir.path().join("missing-run");
    let request = ImportBatchRequest {
        groups: vec![ImportGroupRequest {
            run_directory: Some(run.clone()),
            robot_id: robot,
            destination: Some(ImportDestination::CreateSession {
                label: "Recovered".into(),
            }),
            ..Default::default()
        }],
    };
    let reviewed = library.review_batch(&request, &c).unwrap();
    assert_eq!(reviewed.groups[0].state, ReviewState::Excluded);
    assert!(!reviewed.groups[0].request.run_expanded);
    let request = ImportBatchRequest {
        groups: reviewed.groups.into_iter().map(|g| g.request).collect(),
    };
    std::fs::create_dir(&run).unwrap();
    let file = run.join("available.hoot");
    hoot_file(&file, b'A');
    let refreshed = library.review_batch(&request, &c).unwrap();
    assert_eq!(refreshed.groups[0].state, ReviewState::Ready);
    assert!(refreshed.groups[0].request.run_expanded);
    assert_eq!(refreshed.groups[0].request.inputs, vec![file]);
    assert!(
        library
            .discover("sources", None, &c)
            .unwrap()
            .rows
            .is_empty()
    );
}

#[test]
fn declared_run_review_excludes_files_outside_directory_boundary() {
    let (dir, library, robot) = common::setup();
    let c = Control::default();
    let run = dir.path().join("run");
    std::fs::create_dir(&run).unwrap();
    let outside = dir.path().join("outside.hoot");
    hoot_file(&outside, b'A');
    let request = ImportBatchRequest {
        groups: vec![ImportGroupRequest {
            inputs: vec![outside],
            run_directory: Some(run),
            robot_id: robot,
            destination: Some(ImportDestination::CreateSession {
                label: "Boundary".into(),
            }),
            ..Default::default()
        }],
    };
    let review = library.review_batch(&request, &c).unwrap();
    assert_eq!(review.groups[0].state, ReviewState::Excluded);
    assert!(
        review.groups[0]
            .reasons
            .iter()
            .any(|reason| reason.contains("inside this run folder"))
    );
    let result = library.execute_reviewed_batch_with_progress(&request, &c, assert_no_import_work);
    assert_eq!(result.files.len(), 1);
    assert!(
        matches!(&result.files[0].outcome, ImportFileOutcome::NotAttempted { error } if error.code == "excluded")
    );
    assert!(
        library
            .discover("sources", None, &c)
            .unwrap()
            .rows
            .is_empty()
    );
}

#[test]
#[cfg(any(unix, windows))]
fn malformed_native_paths_reject_unknown_fields() {
    #[cfg(windows)]
    let native = serde_json::json!({"windows_wide": [0xd800], "unexpected": true});
    #[cfg(unix)]
    let native = serde_json::json!({"unix_bytes": [0x80], "unexpected": true});
    for request in [
        serde_json::json!({"inputs": [native.clone()]}),
        serde_json::json!({"run_directory": native}),
    ] {
        assert!(serde_json::from_value::<ImportGroupRequest>(request).is_err());
    }
}

#[test]
fn cached_preview_revalidates_choices_and_execution_rechecks_changed_bytes() {
    use hawk_scope::core::import::review::PreviewInspection;
    let (dir, library, robot) = common::setup();
    let c = Control::default();
    let path = dir.path().join("cached.wpilog");
    common::fixture(&path, false);
    let mut request = ImportBatchRequest {
        groups: vec![group(path.clone(), &robot)],
    };
    let mut cache = PreviewInspection::default();
    assert_eq!(
        library
            .review_batch_cached(&request, &c, &mut cache)
            .unwrap()
            .groups[0]
            .state,
        ReviewState::Ready
    );
    request.groups[0].destination = Some(ImportDestination::CreateSession { label: "".into() });
    assert_eq!(
        library
            .review_batch_cached(&request, &c, &mut cache)
            .unwrap()
            .groups[0]
            .state,
        ReviewState::Decision
    );
    request.groups[0].destination = Some(ImportDestination::CreateSession {
        label: "Practice".into(),
    });
    assert_eq!(
        library
            .review_batch_cached(&request, &c, &mut cache)
            .unwrap()
            .groups[0]
            .state,
        ReviewState::Ready
    );
    // A ready preview must not authorize publication of replacement bytes.
    std::fs::write(&path, b"invalid replacement").unwrap();
    let result = library.execute_reviewed_batch_with_progress(&request, &c, |_, _| Ok(()));
    assert!(matches!(
        result.files[0].outcome,
        ImportFileOutcome::Failed { .. }
    ));
    assert!(
        library
            .discover("sources", None, &c)
            .unwrap()
            .rows
            .is_empty()
    );
}

#[cfg(windows)]
#[test]
fn destination_edits_do_not_reopen_inspected_payloads() {
    use hawk_scope::core::import::review::PreviewInspection;
    use std::os::windows::fs::OpenOptionsExt;
    let (dir, library, robot) = common::setup();
    let path = dir.path().join("locked.wpilog");
    common::fixture(&path, false);
    let mut request = ImportBatchRequest {
        groups: vec![group(path.clone(), &robot)],
    };
    let c = Control::default();
    let mut cache = PreviewInspection::default();
    library
        .review_batch_cached(&request, &c, &mut cache)
        .unwrap();
    let _exclusive = std::fs::OpenOptions::new()
        .read(true)
        .share_mode(0)
        .open(&path)
        .unwrap();
    for name in ["Practice", "Renamed", "Final"] {
        request.groups[0].destination =
            Some(ImportDestination::CreateSession { label: name.into() });
        assert_eq!(
            library
                .review_batch_cached(&request, &c, &mut cache)
                .unwrap()
                .groups[0]
                .state,
            ReviewState::Ready
        );
    }
    assert_eq!(
        library.review_batch(&request, &c).unwrap().groups[0].state,
        ReviewState::Excluded
    );
}

fn assert_no_import_work(_: usize, phase: ImportPhase) -> hawk_scope::core::Result<()> {
    assert!(
        matches!(phase, ImportPhase::Checking | ImportPhase::NotAttempted),
        "Unexpected import work: {phase:?}"
    );
    Ok(())
}
