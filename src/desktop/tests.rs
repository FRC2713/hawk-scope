use super::*;
use serde_json::json;
#[path = "../../tests/common/fixture.rs"]
mod fixture;

#[test]
fn imported_catalog_load_resolves_source_session_and_fields() {
    let (directory, mut app) = app();
    let control = Control::default();
    let robot = app
        .library
        .create_robot("Imported robot", 2026, None, &control)
        .unwrap();
    let input = directory.path().join("desktop.wpilog");
    fixture::fixture(&input, false);
    let imported = app.library.import(&input, &robot, &control).unwrap();
    let source_id = imported.source_id.clone();
    app.catalog = Catalog::load(&app.library, &control).unwrap();
    assert_eq!(app.catalog.sessions.len(), 1);
    assert_eq!(app.catalog.sources.len(), 1);
    assert_eq!(app.catalog.fields.len(), 5);
    let session = app.catalog.sessions[0].id.clone();
    assert_eq!(app.catalog.sessions[0].robot, robot);
    assert_eq!(app.catalog.sources[0].id, source_id);
    assert_eq!(app.catalog.sources[0].session, session);
    assert_eq!(app.catalog.sources_for(&session).count(), 1);
    assert!(
        app.catalog
            .fields
            .iter()
            .all(|field| field.source == source_id && field.robot == robot)
    );
    assert_eq!(app.catalog.matching_fields(&session, false, "").len(), 5);
    app.intake.outcome = Some(Ok(imported));
    assert_eq!(app.imported_session(), Some(session.clone()));
    app.select_session(session.clone());
    assert_eq!(app.selected_session, Some(session));
}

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
    let text = output_text(&output);
    output.textures_delta.clear();
    text
}

fn output_text(output: &egui::FullOutput) -> String {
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
    for shape in &output.shapes {
        collect(&shape.shape, &mut text);
    }
    text
}

fn frame(
    context: &egui::Context,
    events: Vec<egui::Event>,
    mut render: impl FnMut(&mut egui::Ui),
) -> egui::FullOutput {
    context.global_style_mut(|style| style.animation_time = 0.0);
    let mut output = context.run_ui(
        egui::RawInput {
            screen_rect: Some(egui::Rect::from_min_size(
                egui::Pos2::ZERO,
                egui::vec2(800.0, 560.0),
            )),
            events,
            ..Default::default()
        },
        |ui| render(ui),
    );
    output.textures_delta.clear();
    output
}

fn text_rect(output: &egui::FullOutput, text: &str) -> egui::Rect {
    fn find(shape: &egui::Shape, text: &str) -> Option<egui::Rect> {
        match shape {
            egui::Shape::Text(shape) if shape.galley.job.text == text => {
                Some(egui::Rect::from_min_size(shape.pos, shape.galley.size()))
            }
            egui::Shape::Vec(shapes) => shapes.iter().find_map(|shape| find(shape, text)),
            _ => None,
        }
    }
    output
        .shapes
        .iter()
        .find_map(|shape| find(&shape.shape, text))
        .unwrap_or_else(|| panic!("Text {text:?} not rendered:\n{}", output_text(output)))
}

fn click(
    context: &egui::Context,
    position: egui::Pos2,
    mut render: impl FnMut(&mut egui::Ui),
) -> egui::FullOutput {
    frame(
        context,
        vec![
            egui::Event::PointerMoved(position),
            egui::Event::PointerButton {
                pos: position,
                button: egui::PointerButton::Primary,
                pressed: true,
                modifiers: egui::Modifiers::NONE,
            },
        ],
        &mut render,
    );
    frame(
        context,
        vec![egui::Event::PointerButton {
            pos: position,
            button: egui::PointerButton::Primary,
            pressed: false,
            modifiers: egui::Modifiers::NONE,
        }],
        render,
    )
}

fn key_event(key: egui::Key) -> egui::Event {
    egui::Event::Key {
        key,
        physical_key: None,
        pressed: true,
        repeat: false,
        modifiers: egui::Modifiers::NONE,
    }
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
fn catalog_search_changes_selection_without_changing_sql() {
    let (_directory, mut app) = app();
    app.catalog = catalog();
    app.select_session("first".into());
    app.reconcile_selection();
    assert_eq!(app.selected_session.as_deref(), Some("first"));
    app.query.sql = "SELECT 42".into();
    app.search = "Other".into();
    app.reconcile_selection();
    assert_eq!(app.selected_session.as_deref(), None);
    assert!(
        app.selection_message
            .as_ref()
            .unwrap()
            .contains("outside this search")
    );
    assert_eq!(app.query.sql, "SELECT 42");
    app.search = "nothing matches".into();
    app.reconcile_selection();
    assert!(app.selected_session.is_none());
    assert_eq!(app.query.sql, "SELECT 42");
}

#[test]
fn tree_branches_have_independent_identity_and_selection_is_explicit() {
    let (_directory, mut app) = app();
    app.catalog = catalog();
    app.query.sql = "SELECT 42".into();
    let context = egui::Context::default();
    let newer = app.catalog.robot_label("new_robot");
    let older = app.catalog.robot_label("old_robot");
    assert_ne!(newer, older);
    let output = frame(&context, vec![], |ui| app.catalog_view(ui));
    assert!(!output_text(&output).contains("All robots"));
    assert!(!output_text(&output).contains("Robot / event"));
    click(&context, text_rect(&output, &newer).center(), |ui| {
        app.catalog_view(ui)
    });
    let output = frame(&context, vec![], |ui| app.catalog_view(ui));
    assert!(output_text(&output).contains("Practice one · Practice"));
    assert!(!output_text(&output).contains("Other · Practice"));
    click(&context, text_rect(&output, &older).center(), |ui| {
        app.catalog_view(ui)
    });
    let output = frame(&context, vec![], |ui| app.catalog_view(ui));
    assert!(output_text(&output).contains("Practice one · Practice"));
    assert!(output_text(&output).contains("Other · Practice"));
    click(
        &context,
        text_rect(&output, "Practice two · Practice").center(),
        |ui| app.catalog_view(ui),
    );
    assert_eq!(app.selected_session.as_deref(), Some("second"));
    assert!(app.pending_tree_reveal.is_none());
    assert_eq!(app.query.sql, "SELECT 42");
    let session_focus = context.memory(|memory| memory.focused()).unwrap();
    app.select_session("other".into());
    context.memory_mut(|memory| memory.request_focus(session_focus));
    frame(&context, vec![key_event(egui::Key::Enter)], |ui| {
        app.catalog_view(ui)
    });
    assert_eq!(app.selected_session.as_deref(), Some("second"));
    assert_eq!(app.query.sql, "SELECT 42");
}

#[test]
fn reveal_opens_once_and_collapse_survives_view_changes_and_refresh() {
    let (_directory, mut app) = app();
    app.catalog = catalog();
    app.query.sql = "SELECT 42".into();
    app.search = "Other".into();
    app.reveal_session("second".into());
    assert!(app.search.is_empty());
    let context = egui::Context::default();
    frame(&context, vec![], |ui| app.catalog_view(ui));
    let output = frame(&context, vec![], |ui| app.catalog_view(ui));
    assert!(output_text(&output).contains("Practice two · Practice"));
    assert!(output_text(&output).contains(&app.catalog.robot_label("old_robot")));
    assert!(app.pending_tree_reveal.is_none());
    let label = app.catalog.robot_label("new_robot");
    click(&context, text_rect(&output, &label).center(), |ui| {
        app.catalog_view(ui)
    });
    for _ in 0..3 {
        let output = frame(&context, vec![], |ui| app.catalog_view(ui));
        assert!(!output_text(&output).contains("Practice two · Practice"));
        assert!(output_text(&output).contains("Practice two\n")); // inspector stays open
    }
    frame(&context, vec![], |ui| app.query_view(ui));
    app.catalog_job = Some(Job::start(5, |_| Ok(catalog())));
    poll_until(&mut app, |app| app.catalog_job.is_none());
    let output = frame(&context, vec![], |ui| app.catalog_view(ui));
    assert!(!output_text(&output).contains("Practice two · Practice"));
    assert_eq!(app.selected_session.as_deref(), Some("second"));
    assert_eq!(app.query.sql, "SELECT 42");
    app.search = "two".into();
    frame(&context, vec![], |ui| app.catalog_view(ui));
    let output = frame(&context, vec![], |ui| app.catalog_view(ui));
    assert!(output_text(&output).contains("Practice two · Practice"));
    assert!(!output_text(&output).contains("Practice one · Practice"));
    assert!(!output_text(&output).contains(&app.catalog.robot_label("old_robot")));
}

#[test]
fn search_matches_robot_event_and_session_and_distinguishes_empty_states() {
    let (_directory, mut app) = app();
    app.catalog = catalog();
    app.catalog.sessions[1].event = "Championship".into();
    assert_eq!(app.catalog.matching_sessions("COMPETITION").len(), 3);
    assert_eq!(
        app.catalog.matching_sessions("championship")[0].id,
        "second"
    );
    assert_eq!(app.catalog.matching_sessions("two")[0].id, "second");
    app.select_session("first".into());
    app.selected_field = Some(("source_one".into(), "f_velocity".into()));
    app.query.sql = "SELECT 42".into();
    app.search = "missing".into();
    let output = rendered_text(|ui| app.catalog_view(ui));
    assert!(output.contains("No matching sessions or robots."));
    assert!(app.selected_session.is_none());
    assert!(app.selected_field.is_none());
    assert!(!output.contains("Import a log to add a session."));
    app.search.clear();
    app.select_session("first".into());
    app.catalog.sessions.retain(|session| session.id != "first");
    app.reconcile_selection();
    assert!(
        app.selection_message
            .as_ref()
            .unwrap()
            .contains("no longer available")
    );
    assert!(app.selected_session.is_none());
    assert_eq!(app.query.sql, "SELECT 42");
    app.catalog.sessions.clear();
    let context = egui::Context::default();
    let output = frame(&context, vec![], |ui| app.catalog_view(ui));
    assert!(output_text(&output).contains("Import a log to add a session."));
    let label = app.catalog.robot_label("new_robot");
    click(&context, text_rect(&output, &label).center(), |ui| {
        app.catalog_view(ui)
    });
    let output = frame(&context, vec![], |ui| app.catalog_view(ui));
    assert!(output_text(&output).contains("No sessions yet."));
    app.search = "new_robo".into();
    let output = frame(&context, vec![], |ui| app.catalog_view(ui));
    assert!(output_text(&output).contains(&label));
    assert!(!output_text(&output).contains("No matching"));
}

#[test]
fn flat_field_and_result_cells_support_pointer_and_keyboard_selection() {
    let (_directory, mut app) = app();
    app.catalog = catalog();
    app.select_session("first".into());
    app.query.sql = "SELECT 42".into();
    let context = egui::Context::default();
    let output = frame(&context, vec![], |ui| app.catalog_view(ui));
    click(
        &context,
        text_rect(&output, "Drive \"velocity\"").center(),
        |ui| app.catalog_view(ui),
    );
    assert_eq!(
        app.selected_field,
        Some(("source_one".into(), "f_velocity".into()))
    );
    let field_focus = context.memory(|memory| memory.focused()).unwrap();
    app.selected_field = None;
    context.memory_mut(|memory| memory.request_focus(field_focus));
    frame(&context, vec![key_event(egui::Key::Enter)], |ui| {
        app.catalog_view(ui)
    });
    assert_eq!(
        app.selected_field,
        Some(("source_one".into(), "f_velocity".into()))
    );
    assert_eq!(app.query.sql, "SELECT 42");

    app.query.result = Some(result());
    let output = frame(&context, vec![], |ui| app.query_view(ui));
    click(
        &context,
        text_rect(&output, "9007199254740993").center(),
        |ui| app.query_view(ui),
    );
    assert_eq!(app.query.selected_cell, Some((0, 0)));
    let cell_focus = context.memory(|memory| memory.focused()).unwrap();
    app.query.selected_cell = None;
    context.memory_mut(|memory| memory.request_focus(cell_focus));
    frame(&context, vec![key_event(egui::Key::Enter)], |ui| {
        app.query_view(ui)
    });
    assert_eq!(app.query.selected_cell, Some((0, 0)));
    let output = frame(&context, vec![], |ui| app.query_view(ui));
    assert!(output_text(&output).contains("Copy exact value"));
    let output = click(
        &context,
        text_rect(&output, "Copy exact value").center(),
        |ui| app.query_view(ui),
    );
    assert!(output.platform_output.commands.iter().any(|command| matches!(command, egui::OutputCommand::CopyText(text) if text == "9007199254740993")));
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
    app.select_session("other".into());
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
    assert_eq!(app.pending_tree_reveal.as_deref(), Some("second"));
    let context = egui::Context::default();
    frame(&context, vec![], |ui| app.catalog_view(ui));
    let output = frame(&context, vec![], |ui| app.catalog_view(ui));
    assert!(output_text(&output).contains("Practice two · Practice"));
    assert_eq!(app.search, "two");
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
    let mut session = catalog().sessions.remove(0);
    session.robot = "long_robot".into();
    session.name =
        "A practice session with a deliberately long descriptive name and event context.wpilog"
            .into();
    let leaf = format!("{} · {}", session.title(), session.group());
    app.catalog.sessions.push(session);
    app.reveal_session("first".into());
    let context = egui::Context::default();
    frame(&context, vec![], |ui| app.catalog_view(ui));
    let mut positions = vec![];
    for _ in 0..8 {
        let output = frame(&context, vec![], |ui| app.catalog_view(ui));
        let inspector_x = text_rect(&output, "Fields").left();
        let header = text_rect(&output, &app.catalog.robot_label("long_robot"));
        assert!(text_rect(&output, "Refresh").top() < 30.0);
        assert!(header.top() < 70.0);
        assert!(header.right() < inspector_x);
        assert!(text_rect(&output, &leaf).right() < inspector_x);
        positions.push(inspector_x);
    }
    let smallest = positions.iter().copied().fold(f32::INFINITY, f32::min);
    let largest = positions.iter().copied().fold(f32::NEG_INFINITY, f32::max);
    assert!(
        largest - smallest < 1.0,
        "catalog panel grew across repaints: {positions:?}"
    );
}
