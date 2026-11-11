use super::*;
use serde_json::json;

fn app() -> (tempfile::TempDir, Desktop) {
    let directory = tempfile::tempdir().unwrap();
    let mut app = Desktop::new(Library::open(directory.path()).unwrap());
    app.catalog_job = None;
    app.loaded = true;
    (directory, app)
}
fn catalog() -> Catalog {
    let robot = |id: &str| model::Robot {
        id: id.into(),
        name: "Competition".into(),
        season: "2026".into(),
        team: "2713".into(),
    };
    let session = |id: &str, robot: &str, name: &str| model::Session {
        id: id.into(),
        robot: robot.into(),
        kind: "practice".into(),
        event: String::new(),
        number: String::new(),
        match_type: String::new(),
        name: name.into(),
    };
    let source = |id: &str, session: &str| model::Source {
        id: id.into(),
        session: session.into(),
        recording: format!("rec_{id}"),
        original: format!("C:/logs/{id}.wpilog"),
        retained: format!("originals/{id}.wpilog"),
        bytes: 123,
        observations: "5".into(),
        hash: "hash".into(),
        decoder: "decoder".into(),
    };
    let field = |source: &str, robot: &str| model::Field {
        robot: robot.into(),
        source: source.into(),
        name: "Drive \"velocity\"".into(),
        declared: "double".into(),
        column: "f_velocity".into(),
        metadata: "{\"unit\":\"m/s\"}".into(),
    };
    Catalog {
        robots: vec![robot("new_robot"), robot("old_robot")],
        sessions: vec![
            session("first", "new_robot", "Practice one.wpilog"),
            session("second", "new_robot", "Practice two.wpilog"),
            session("other", "old_robot", "Other.wpilog"),
        ],
        sources: vec![
            source("source_one", "first"),
            source("source_two", "second"),
            source("source_other", "other"),
        ],
        fields: vec![
            field("source_one", "new_robot"),
            field("source_two", "new_robot"),
            field("source_other", "old_robot"),
        ],
        snapshot: "2".into(),
    }
}
fn result() -> QueryResult {
    QueryResult {
        columns: vec![crate::core::query::Column {
            name: "value".into(),
            logical_type: "BIGINT".into(),
            encoding: "decimal-string",
        }],
        rows: vec![vec![json!("9007199254740993")]],
        complete: true,
        snapshot_id: "2".into(),
        run_id: "previous".into(),
        limit_reason: None,
    }
}
fn poll_until(app: &mut Desktop, done: impl Fn(&Desktop) -> bool) {
    let deadline = Instant::now() + Duration::from_secs(5);
    loop {
        app.poll();
        if done(app) {
            break;
        }
        assert!(Instant::now() < deadline);
        std::thread::sleep(Duration::from_millis(5));
    }
}
pub(super) fn rendered_text(mut render: impl FnMut(&mut egui::Ui)) -> String {
    let context = egui::Context::default();
    let mut output = context.run_ui(
        egui::RawInput {
            screen_rect: Some(egui::Rect::from_min_size(
                egui::Pos2::ZERO,
                egui::vec2(1000.0, 700.0),
            )),
            ..Default::default()
        },
        |ui| render(ui),
    );
    fn collect(shape: &egui::Shape, values: &mut String) {
        match shape {
            egui::Shape::Text(text) => {
                values.push_str(&text.galley.job.text);
                values.push('\n');
            }
            egui::Shape::Vec(shapes) => {
                for shape in shapes {
                    collect(shape, values);
                }
            }
            _ => {}
        }
    }
    let mut text = String::new();
    output.textures_delta.clear();
    for shape in output.shapes {
        collect(&shape.shape, &mut text);
    }
    text
}

#[test]
fn session_fields_keep_exact_source_bindings_and_sql_is_explicit() {
    let catalog = catalog();
    let first = catalog.matching_fields("first", false, "VELOCITY");
    assert_eq!(first.len(), 1);
    assert_eq!(first[0].source, "source_one");
    let all = catalog.matching_fields("first", true, "");
    assert_eq!(all.len(), 2);
    assert_ne!(all[0].key(), all[1].key());
    assert_eq!(all[0].unit().as_deref(), Some("m/s"));
    let session_sql = model::session_sql(catalog.session("first").unwrap());
    assert!(session_sql.contains("WHERE _hs_session_id = 'first'"));
    crate::core::query::validate(&session_sql).unwrap();
    let field_sql = model::field_sql(first[0]);
    assert!(field_sql.contains("WHERE _hs_source_id = 'source_one'"));
    assert!(field_sql.contains("AS \"Drive \"\"velocity\"\"\""));
    crate::core::query::validate(&field_sql).unwrap();
}

#[test]
fn catalog_filter_changes_selection_without_changing_sql() {
    let (_directory, mut app) = app();
    app.catalog = catalog();
    app.select_session("first".into());
    app.reconcile_selection();
    assert_eq!(app.selected_session.as_deref(), Some("first"));
    app.query.sql = "SELECT 42".into();
    app.robot_filter = Some("old_robot".into());
    app.reconcile_selection();
    assert_eq!(app.selected_session.as_deref(), None);
    assert!(
        app.selection_message
            .as_ref()
            .unwrap()
            .contains("outside these filters")
    );
    assert_eq!(app.query.sql, "SELECT 42");
    app.search = "nothing matches".into();
    app.reconcile_selection();
    assert!(app.selected_session.is_none());
    assert_eq!(app.query.sql, "SELECT 42");
}

#[test]
fn sql_replacement_protects_edits_but_not_generated_or_exported_sql() {
    let (_directory, mut app) = app();
    app.use_sql("SELECT 1".into());
    assert!(!app.query.dirty());
    app.query.sql = "SELECT 2".into();
    app.use_sql("SELECT 3".into());
    assert_eq!(app.query.sql, "SELECT 2");
    assert_eq!(app.pending_sql.as_deref(), Some("SELECT 3"));
    app.pending_sql = None;
    app.query.safe_sql = app.query.sql.clone(); // successful Export SQL
    app.use_sql("SELECT 4".into());
    assert_eq!(app.query.sql, "SELECT 4");
    assert!(!app.query.dirty());
    let (release, gate) = mpsc::channel();
    app.query.job = Some(Job::start(5, move |_| {
        gate.recv().unwrap();
        Ok(result())
    }));
    app.use_sql("SELECT 5".into());
    assert_eq!(app.query.sql, "SELECT 4");
    release.send(()).unwrap();
    poll_until(&mut app, |app| app.query.job.is_none());
}

#[test]
fn new_intake_defaults_newest_robot_and_pending_work_survives_hiding() {
    let (_directory, mut app) = app();
    app.catalog = catalog();
    app.robot_filter = Some("old_robot".into());
    app.set_import("one.wpilog".into());
    assert_eq!(app.intake.robot, "new_robot");
    app.intake.robot = "old_robot".into();
    app.intake.visible = false;
    app.intake.visible = true;
    assert_eq!(app.intake.robot, "old_robot");
    let (release, gate) = mpsc::channel();
    app.intake.running = true;
    app.mutation = Some(Job::start(5, move |_| {
        gate.recv().unwrap();
        Ok(Mutation::Imported(ImportOutcome {
            status: "duplicate_skipped".into(),
            source_id: "source_other".into(),
            robot_id: "old_robot".into(),
            observations: 5,
        }))
    }));
    app.set_import("replacement.wpilog".into());
    assert_eq!(
        app.intake.path.as_deref(),
        Some(std::path::Path::new("one.wpilog"))
    );
    release.send(()).unwrap();
    poll_until(&mut app, |app| app.mutation.is_none());
    assert!(!app.intake.running);
    assert_eq!(
        app.intake
            .outcome
            .as_ref()
            .unwrap()
            .as_ref()
            .unwrap()
            .robot_id,
        "old_robot"
    );
}

#[test]
fn import_session_resolution_never_uses_destination_as_fallback() {
    let (_directory, mut app) = app();
    app.catalog = catalog();
    app.intake.robot = "new_robot".into();
    app.intake.outcome = Some(Ok(ImportOutcome {
        status: "duplicate_skipped".into(),
        source_id: "source_other".into(),
        robot_id: "old_robot".into(),
        observations: 5,
    }));
    assert_eq!(app.imported_session().as_deref(), Some("other"));
    app.catalog.sources.clear();
    assert!(app.imported_session().is_none());
}

#[test]
fn older_refresh_cannot_hide_completed_mutation() {
    let (_directory, mut app) = app();
    let (release, gate) = mpsc::channel();
    app.catalog_job = Some(Job::start(5, move |_| {
        gate.recv().unwrap();
        Ok(catalog())
    }));
    app.mutation = Some(Job::start(5, |_| {
        Ok(Mutation::Created("created_robot".into()))
    }));
    poll_until(&mut app, |app| app.mutation.is_none());
    assert!(app.reload_pending);
    release.send(()).unwrap();
    poll_until(&mut app, |app| app.catalog_job.is_none());
    assert_eq!(app.catalog.snapshot, "");
    assert_eq!(app.intake.robot, "created_robot");
}

#[test]
fn failed_and_cancelled_reruns_keep_previous_result_provenance() {
    for code in ["invalid_sql", "cancelled", "timeout"] {
        let (_directory, mut app) = app();
        app.query.result = Some(result());
        app.query.result_sql = "SELECT 1".into();
        app.query.result_time = "previous time".into();
        app.query.elapsed = Some(Duration::from_millis(2));
        app.query.executed_sql = "SELECT broken".into();
        app.query.job = Some(Job::start(5, move |_| {
            Err(Error::new(code, "test outcome"))
        }));
        poll_until(&mut app, |app| app.query.job.is_none());
        assert_eq!(app.query.result_sql, "SELECT 1");
        assert_eq!(app.query.result_time, "previous time");
        assert_eq!(app.query.result.as_ref().unwrap().run_id, "previous");
        assert_eq!(app.query.error.as_ref().unwrap().code, code);
        assert!(!app.query.reset_result_scroll);
        assert_eq!(app.view, View::Catalog);
    }
}

#[test]
fn new_result_waits_for_sql_view_before_resetting_scroll_once() {
    let (_directory, mut app) = app();
    app.query.job = Some(Job::start(5, |_| Ok(result())));
    poll_until(&mut app, |app| app.query.job.is_none());
    assert!(app.query.reset_result_scroll);
    rendered_text(|ui| app.catalog_view(ui));
    assert!(app.query.reset_result_scroll);
    rendered_text(|ui| app.query_view(ui));
    assert!(!app.query.reset_result_scroll);
    app.query.sql = "SELECT edited".into();
    rendered_text(|ui| app.query_view(ui));
    assert!(!app.query.reset_result_scroll);
}

#[test]
fn worker_panic_is_an_actionable_error() {
    let mut job = Job::<()>::start(5, |_| panic!("test"));
    let deadline = Instant::now() + Duration::from_secs(5);
    loop {
        if let Some(result) = job.poll() {
            assert_eq!(result.unwrap_err().code, "worker_failed");
            break;
        }
        assert!(Instant::now() < deadline);
        std::thread::sleep(Duration::from_millis(5));
    }
}

#[test]
fn states_do_not_render_failure_as_empty_success() {
    let (_directory, mut app) = app();
    app.loaded = false;
    app.catalog_error = Some(Error::new("io", "Unreadable catalog"));
    let text = rendered_text(|ui| app.catalog_view(ui));
    assert!(text.contains("Unreadable catalog"));
    assert!(!text.contains("No sessions yet"));
    app.query.error = Some(Error::new("cancelled", "Operation cancelled"));
    let text = rendered_text(|ui| app.query_view(ui));
    assert!(text.contains("Query cancelled"));
    assert!(!text.contains("0 rows"));
    app.query.error = None;
    let mut empty = result();
    empty.rows.clear();
    app.query.result = Some(empty);
    let text = rendered_text(|ui| app.query_view(ui));
    assert!(text.contains("0 rows"));
    assert!(text.contains("value"));
    assert!(text.contains("BIGINT"));
    app.query.result.as_mut().unwrap().complete = false;
    app.query.result.as_mut().unwrap().limit_reason = Some(json!({"kind":"bytes","limit":16}));
    let text = rendered_text(|ui| app.query_view(ui));
    assert!(text.contains("Truncated:"));
    assert!(text.contains("bytes"));
}

#[test]
fn query_shortcut_requires_editor_focus_and_respects_confirmation() {
    let (_directory, mut app) = app();
    let context = egui::Context::default();
    let input = || egui::RawInput {
        screen_rect: Some(egui::Rect::from_min_size(
            egui::Pos2::ZERO,
            egui::vec2(1000.0, 700.0),
        )),
        events: vec![egui::Event::Key {
            key: egui::Key::Enter,
            physical_key: None,
            pressed: true,
            repeat: false,
            modifiers: egui::Modifiers::CTRL,
        }],
        ..Default::default()
    };
    let mut output = context.run_ui(input(), |ui| app.query_view(ui));
    output.textures_delta.clear();
    assert!(app.query.job.is_none());
    context.memory_mut(|memory| memory.request_focus(egui::Id::unique("sql_text")));
    app.pending_sql = Some("SELECT 2".into());
    let mut output = context.run_ui(input(), |ui| app.query_view(ui));
    output.textures_delta.clear();
    assert!(app.query.job.is_none());
    app.pending_sql = None;
    context.memory_mut(|memory| memory.request_focus(egui::Id::unique("sql_text")));
    let mut output = context.run_ui(input(), |ui| app.query_view(ui));
    output.textures_delta.clear();
    assert!(app.query.job.is_some());
}

#[test]
fn first_refresh_reconciles_result_snapshot_without_false_staleness() {
    let (_directory, mut app) = app();
    app.loaded = false;
    app.search = "two".into();
    app.query.result = Some(result());
    app.query.stale = true;
    app.catalog_job = Some(Job::start(5, |_| Ok(catalog())));
    poll_until(&mut app, |app| app.catalog_job.is_none());
    assert!(!app.query.stale);
    assert_eq!(app.selected_session.as_deref(), Some("second"));
}

#[test]
fn catalog_pane_width_stays_stable_across_repaints() {
    let (_directory, mut app) = app();
    app.catalog.robots.push(model::Robot {
        id: "long_robot".into(),
        name: "A competition robot with a deliberately long descriptive name".into(),
        season: "2026".into(),
        team: "2713".into(),
    });
    app.robot_filter = Some("long_robot".into());
    let context = egui::Context::default();
    let mut positions = vec![];
    for _ in 0..8 {
        let mut output = context.run_ui(
            egui::RawInput {
                screen_rect: Some(egui::Rect::from_min_size(
                    egui::Pos2::ZERO,
                    egui::vec2(1160.0, 800.0),
                )),
                ..Default::default()
            },
            |ui| app.catalog_view(ui),
        );
        fn find(shape: &egui::Shape) -> Option<f32> {
            match shape {
                egui::Shape::Text(text) if text.galley.job.text == "No sessions yet." => {
                    Some(text.pos.x)
                }
                egui::Shape::Vec(shapes) => shapes.iter().find_map(find),
                _ => None,
            }
        }
        positions.push(
            output
                .shapes
                .iter()
                .find_map(|shape| find(&shape.shape))
                .unwrap(),
        );
        output.textures_delta.clear();
    }
    let smallest = positions.iter().copied().fold(f32::INFINITY, f32::min);
    let largest = positions.iter().copied().fold(f32::NEG_INFINITY, f32::max);
    assert!(
        largest - smallest < 1.0,
        "catalog panel grew across repaints: {positions:?}"
    );
}
