#[cfg(feature = "lifecycle-benchmark")]
pub mod benchmark;
mod catalog;
mod history_ui;
mod import_ui;
mod knowledge_ui;
mod library_ui;
mod log_ui;
mod model;
mod query_ui;
mod signal_ui;
mod sync_ui;

use crate::core::{
    Control, Error, Library, Result,
    import::{
        ImportBatchOutcome, ImportDestination, ImportFileOutcome, ImportOutcome, ImportPhase,
        review::{
            ImportBatchRequest, ImportBatchReview, ImportGroupRequest, PreviewInspection,
            ReviewState,
        },
    },
    query::{Limits, QueryResult},
};
use eframe::egui::{self, RichText};
use egui_extras::{Column, TableBuilder};
use model::Catalog;
use std::{
    path::PathBuf,
    sync::mpsc::{self, Receiver, TryRecvError},
    thread::JoinHandle,
    time::{Duration, Instant},
};

struct Job<T> {
    receiver: Receiver<Result<T>>,
    control: Control,
    handle: Option<JoinHandle<()>>,
    started: Instant,
}
impl<T: Send + 'static> Job<T> {
    fn start(seconds: u64, task: impl FnOnce(Control) -> Result<T> + Send + 'static) -> Self {
        let (sender, receiver) = mpsc::channel();
        let control = Control::new(Duration::from_secs(seconds));
        let worker = control.clone();
        let handle = std::thread::spawn(move || {
            let result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| task(worker)))
                .unwrap_or_else(|_| {
                    Err(Error::new(
                        "worker_failed",
                        "Background operation stopped unexpectedly. Retry the operation.",
                    ))
                });
            if let Err(error) = &result {
                crate::diagnostics::log("ERROR", format!("Background operation: {error}"));
            }
            let _ = sender.send(result);
        });
        Self {
            receiver,
            control,
            handle: Some(handle),
            started: Instant::now(),
        }
    }
    fn poll(&mut self) -> Option<Result<T>> {
        match self.receiver.try_recv() {
            Ok(result) => Some(result),
            Err(TryRecvError::Disconnected) => Some(Err(Error::new(
                "worker_failed",
                "Background operation disconnected. Retry the operation.",
            ))),
            Err(TryRecvError::Empty) => None,
        }
    }
    fn cancel(&self) {
        self.control.cancel();
    }
    fn cancelling(&self) -> bool {
        self.control
            .cancelled
            .load(std::sync::atomic::Ordering::SeqCst)
    }
}
impl<T> Drop for Job<T> {
    fn drop(&mut self) {
        self.control.cancel();
        if let Some(handle) = self.handle.take() {
            let _ = handle.join();
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum View {
    Catalog,
    Sql,
    Log,
}

struct Query {
    sql: String,
    safe_sql: String,
    source_history_id: Option<String>,
    requested_context: crate::core::history::Context,
    history_save: Option<crate::core::history::SaveStatus>,
    history_visible: bool,
    job: Option<Job<QueryResult>>,
    executed_sql: String,
    result_sql: String,
    result: Option<QueryResult>,
    error: Option<Error>,
    export_message: Option<Result<String>>,
    elapsed: Option<Duration>,
    result_time: String,
    stale: bool,
    selected_cell: Option<(usize, usize)>,
    reset_result_scroll: bool,
    focus_editor: bool,
}
impl Query {
    fn new(sql: String) -> Self {
        Self {
            safe_sql: sql.clone(),
            source_history_id: None,
            requested_context: Default::default(),
            history_save: None,
            history_visible: false,
            sql,
            job: None,
            executed_sql: String::new(),
            result_sql: String::new(),
            result: None,
            error: None,
            export_message: None,
            elapsed: None,
            result_time: String::new(),
            stale: false,
            selected_cell: None,
            reset_result_scroll: false,
            focus_editor: false,
        }
    }
    fn dirty(&self) -> bool {
        self.sql != self.safe_sql
    }
    fn replace(&mut self, sql: String) {
        self.source_history_id = None;
        self.safe_sql = sql.clone();
        self.sql = sql;
        self.export_message = None;
        self.focus_editor = true;
    }
}

enum Mutation {
    Created(String),
    Imported(ImportBatchOutcome),
}

#[derive(Default)]
struct Intake {
    visible: bool,
    request: ImportBatchRequest,
    review: Option<ImportBatchReview>,
    inspection: std::sync::Arc<std::sync::Mutex<PreviewInspection>>,
    review_job: Option<Job<ImportBatchReview>>,
    review_error: Option<Error>,
    review_due: Option<Instant>,
    executing_paths: Vec<PathBuf>,
    executing_context: Vec<(usize, ImportGroupRequest)>,
    history_context: Vec<Vec<(usize, ImportGroupRequest)>>,
    history: Vec<ImportBatchOutcome>,
    import_error: Option<Error>,
    robot: String,
    running: bool,
    progress: std::sync::Arc<std::sync::Mutex<Vec<Option<ImportPhase>>>>,
    creating: bool,
    creating_group: Option<usize>,
    focus_name: bool,
    name: String,
    season: i32,
    team: String,
    create_error: Option<Error>,
}

#[derive(Default)]
struct PracticeDraft {
    dirty: bool,
    name: String,
    tags: String,
    error: Option<Error>,
}

#[derive(Default)]
struct SignalDraft {
    robot: String,
    signal: Option<String>,
    revision: i64,
    name: String,
    aliases: String,
    fields: Vec<String>,
    error: Option<Error>,
    removing: bool,
    confirm: bool,
}

struct Desktop {
    library: Library,
    catalog: Catalog,
    catalog_job: Option<Job<Catalog>>,
    catalog_error: Option<Error>,
    confirm_delete_library: bool,
    deleting_library: bool,
    reload_pending: bool,
    loaded: bool,
    view: View,
    selected_session: Option<String>,
    pending_tree_reveal: Option<String>,
    tree_search: String,
    selection_message: Option<String>,
    search: String,
    field_search: String,
    all_robot_fields: bool,
    selected_field: Option<(String, String)>,
    query: Query,
    pending_sql: Option<String>,
    pending_history_id: Option<String>,
    history: history_ui::History,
    knowledge: knowledge_ui::Knowledge,
    sync: sync_ui::SyncPanel,
    mutation: Option<Job<Mutation>>,
    intake: Intake,
    retired_reviews: Vec<Job<ImportBatchReview>>,
    library_details: bool,
    practice_drafts: std::collections::HashMap<String, PracticeDraft>,
    practice_job: Option<Job<String>>,
    signal_draft: Option<SignalDraft>,
    signal_job: Option<Job<()>>,
    practice_saving: Option<String>,
    practice_saved: Option<String>,
    storage_job: Option<Job<crate::core::storage::ManagedStorage>>,
    storage_result: Option<Result<crate::core::storage::ManagedStorage>>,
    folder_job: Option<Job<()>>,
    folder_result: Option<Result<()>>,
    folder_opener: fn(&std::path::Path, &Control) -> Result<()>,
    closing: bool,
    confirm_exit: bool,
    notice: Option<String>,
    import_trigger: Option<egui::Id>,
    dialog_return_focus: Option<egui::Id>,
}

impl Desktop {
    fn new(library: Library) -> Self {
        let mut app = Self {
            library,
            catalog: Catalog::default(),
            catalog_job: None,
            catalog_error: None,
            confirm_delete_library: false,
            deleting_library: false,
            reload_pending: false,
            loaded: false,
            view: View::Catalog,
            selected_session: None,
            pending_tree_reveal: None,
            tree_search: String::new(),
            selection_message: None,
            search: String::new(),
            field_search: String::new(),
            all_robot_fields: false,
            selected_field: None,
            query: Query::new("SELECT * FROM catalog.sessions;".into()),
            pending_sql: None,
            pending_history_id: None,
            history: Default::default(),
            knowledge: Default::default(),
            sync: Default::default(),
            mutation: None,
            intake: Intake::default(),
            retired_reviews: Vec::new(),
            library_details: false,
            practice_drafts: Default::default(),
            practice_job: None,
            signal_draft: None,
            signal_job: None,
            practice_saving: None,
            practice_saved: None,
            storage_job: None,
            storage_result: None,
            folder_job: None,
            folder_result: None,
            folder_opener: library_ui::open_folder,
            closing: false,
            confirm_exit: false,
            notice: None,
            import_trigger: None,
            dialog_return_focus: None,
        };
        app.reload();
        app
    }
    fn reload(&mut self) {
        if self.catalog_job.is_some() {
            self.reload_pending = true;
            return;
        }
        self.reload_pending = false;
        self.catalog_error = None;
        let library = self.library.clone();
        self.catalog_job = Some(Job::start(120, move |control| {
            Catalog::load(&library, &control)
        }));
    }
    fn select_session(&mut self, id: String) {
        self.selection_message = None;
        if self.selected_session.as_ref() != Some(&id) {
            self.selected_field = None;
            self.field_search.clear();
            self.all_robot_fields = false;
        }
        self.selected_session = Some(id);
    }
    fn reveal_session(&mut self, id: String) {
        self.search.clear();
        self.select_session(id.clone());
        self.pending_tree_reveal = Some(id);
    }
    fn use_sql(&mut self, sql: String) {
        self.use_history_sql(sql, None);
    }
    fn use_history_sql(&mut self, sql: String, source: Option<String>) {
        if self.query.job.is_some() {
            self.notice =
                Some("Wait for the query to finish, or cancel it before replacing SQL.".into());
        } else if self.query.dirty() && self.query.sql != sql {
            self.pending_sql = Some(sql);
            self.pending_history_id = source;
        } else {
            self.query.replace(sql);
            self.query.source_history_id = source;
            self.view = View::Sql;
        }
    }
    fn pick_import(&mut self) {
        if self.mutation.is_some() {
            self.intake.visible = true;
            return;
        }
        if let Some(paths) = rfd::FileDialog::new()
            .add_filter("Robot logs", &["wpilog", "hoot"])
            .pick_files()
        {
            self.add_imports(paths);
        }
    }
    fn pick_run(&mut self) {
        if self.mutation.is_none()
            && let Some(path) = rfd::FileDialog::new().pick_folder()
        {
            self.add_imports(vec![path]);
        }
    }
    #[cfg(test)]
    fn set_import(&mut self, path: PathBuf) {
        if self.mutation.is_some() {
            self.notice = Some("Wait for the current import or robot creation to finish before choosing another file.".into());
            self.intake.visible = true;
            return;
        }
        self.reset_intake();
        self.add_imports(vec![path]);
    }
    fn add_imports(&mut self, paths: Vec<PathBuf>) {
        if self.mutation.is_some() {
            self.notice = Some(
                "Wait for the current import or robot creation to finish before adding files."
                    .into(),
            );
            self.intake.visible = true;
            return;
        }
        if self.intake.request.groups.is_empty() {
            self.intake.robot = self
                .catalog
                .robots
                .first()
                .map(|r| r.id.clone())
                .unwrap_or_default();
            self.intake.season = model::current_year();
        }
        for path in paths {
            let run = path.is_dir();
            self.intake.request.groups.push(ImportGroupRequest {
                inputs: if run { Vec::new() } else { vec![path.clone()] },
                run_directory: run.then_some(path),
                robot_id: self.intake.robot.clone(),
                ..Default::default()
            });
        }
        self.intake.visible = true;
        self.refresh_review();
    }
    fn remove_import(&mut self, index: usize) {
        if self.mutation.is_some()
            || self.intake.running
            || index >= self.intake.request.groups.len()
        {
            return;
        }
        self.intake.request.groups.remove(index);
        if let Some(creating) = self.intake.creating_group {
            if creating == index {
                self.cancel_robot_form();
            } else if creating > index {
                self.intake.creating_group = Some(creating - 1);
            }
        }
        // Historical requests keep their original indices and destinations.
        self.schedule_review();
    }
    fn retire_review(&mut self) {
        if let Some(job) = self.intake.review_job.take() {
            job.cancel();
            self.retired_reviews.push(job);
        }
    }
    #[cfg(test)]
    fn reset_intake(&mut self) {
        if self.has_uncertain_import() {
            self.intake.visible = true;
            return;
        }
        self.clear_intake();
    }
    fn acknowledge_checked_sources(&mut self) {
        self.clear_intake();
    }
    fn clear_intake(&mut self) {
        self.retire_review();
        self.intake = Intake::default();
    }
    fn dismiss_import(&mut self) {
        self.intake.visible = false;
        if self.intake.running || self.has_uncertain_import() {
            return;
        }
        if self.intake.request.groups.is_empty() {
            self.intake.history.clear();
            self.intake.history_context.clear();
        }
    }
    fn remove_completed_groups(&mut self, outcome: &ImportBatchOutcome) {
        let mut completed = vec![false; self.intake.request.groups.len()];
        let mut unfinished = vec![false; completed.len()];
        for (file, (index, _)) in outcome.files.iter().zip(&self.intake.executing_context) {
            if let (Some(done), Some(pending)) =
                (completed.get_mut(*index), unfinished.get_mut(*index))
            {
                if matches!(file.outcome, ImportFileOutcome::Completed { .. }) {
                    *done = true;
                } else {
                    *pending = true;
                }
            }
        }
        let mut index = 0;
        self.intake.request.groups.retain(|_| {
            let keep = !completed[index] || unfinished[index];
            index += 1;
            keep
        });
    }
    fn schedule_review(&mut self) {
        self.retire_review();
        self.intake.review = None;
        self.intake.review_error = None;
        self.intake.review_due = (!self.intake.request.groups.is_empty())
            .then(|| Instant::now() + Duration::from_millis(300));
    }
    fn refresh_review(&mut self) {
        self.intake.inspection = Default::default();
        self.review_with_inspection();
    }
    fn review_with_inspection(&mut self) {
        self.retire_review();
        self.intake.review_due = None;
        self.intake.review = None;
        self.intake.review_error = None;
        if self.intake.request.groups.is_empty() {
            return;
        }
        let request = self.intake.request.clone();
        let library = self.library.clone();
        let inspection = self.intake.inspection.clone();
        self.intake.review_job = Some(Job::start(1800, move |control| {
            let mut inspection = inspection.lock().map_err(|_| {
                Error::new(
                    "worker_failed",
                    "File check stopped unexpectedly. Recheck files.",
                )
            })?;
            control.check()?;
            library.review_batch_cached(&request, &control, &mut inspection)
        }));
    }
    fn change_group_robot(&mut self, index: usize, robot: String) {
        if let Some(group) = self.intake.request.groups.get_mut(index) {
            if group.robot_id != robot {
                group.robot_id = robot.clone();
                group.allow_additional_robot_for = None;
                if matches!(
                    group.destination,
                    Some(ImportDestination::AttachSession { .. })
                ) {
                    group.destination = None;
                }
            }
        }
        self.intake.robot = robot;
    }
    fn any_busy(&self) -> bool {
        self.knowledge.busy()
            || self.sync.busy()
            || self.history.busy()
            || self.catalog_job.is_some()
            || self.practice_job.is_some()
            || self.signal_job.is_some()
            || self.storage_job.is_some()
            || self.folder_job.is_some()
            || self.mutation.is_some()
            || self.query.job.is_some()
            || self.intake.review_job.is_some()
            || (!self.closing && self.intake.review_due.is_some())
            || !self.retired_reviews.is_empty()
    }
    fn user_work_running(&self) -> bool {
        self.signal_job.is_some()
            || self.sync.running()
            || self.practice_job.is_some()
            || self.mutation.is_some()
            || self.query.job.is_some()
    }
    fn cancel_all(&self) {
        self.history.cancel();
        self.knowledge.cancel();
        self.sync.cancel();
        if let Some(job) = &self.signal_job {
            job.cancel();
        }
        if let Some(job) = &self.practice_job {
            job.cancel();
        }
        if let Some(job) = &self.storage_job {
            job.cancel();
        }
        if let Some(job) = &self.folder_job {
            job.cancel();
        }
        if let Some(job) = &self.intake.review_job {
            job.cancel();
        }
        if let Some(job) = &self.catalog_job {
            job.cancel();
        }
        if let Some(job) = &self.mutation {
            job.cancel();
        }
        if let Some(job) = &self.query.job {
            job.cancel();
        }
    }
    fn poll(&mut self) {
        self.history.poll();
        self.knowledge.poll();
        if self.sync.poll(&self.library) {
            self.reload();
        }
        if let Some(operation) = self.history.saved_retry.take() {
            if let Some(status) = &mut self.query.history_save {
                if status.operation_id == operation {
                    status.saved = true;
                    status.error = None;
                }
            }
        }
        if let Some(result) = self.signal_job.as_mut().and_then(Job::poll) {
            self.signal_job = None;
            match result {
                Ok(()) => {
                    self.signal_draft = None;
                    self.reload();
                }
                Err(error) => {
                    if let Some(draft) = &mut self.signal_draft {
                        draft.error = Some(error);
                    }
                }
            }
        }

        if let Some(result) = self.storage_job.as_mut().and_then(Job::poll) {
            self.storage_job = None;
            self.storage_result = Some(result);
        }
        if let Some(result) = self.folder_job.as_mut().and_then(Job::poll) {
            self.folder_job = None;
            self.folder_result = Some(result);
        }
        if let Some(result) = self.practice_job.as_mut().and_then(Job::poll) {
            self.practice_job = None;
            let saving = self.practice_saving.take();
            match result {
                Ok(id) => {
                    self.practice_saved = Some(id);
                    self.reload();
                }
                Err(error) => {
                    if let Some(draft) = saving.and_then(|id| self.practice_drafts.get_mut(&id)) {
                        draft.error = Some(error);
                    }
                }
            }
        }
        self.retired_reviews
            .retain(|job| !job.handle.as_ref().is_none_or(JoinHandle::is_finished));
        if !self.closing
            && self
                .intake
                .review_due
                .is_some_and(|due| Instant::now() >= due)
        {
            self.review_with_inspection();
        }
        if let Some(result) = self.intake.review_job.as_mut().and_then(Job::poll) {
            self.intake.review_job = None;
            match result {
                Ok(review) => {
                    for (group, reviewed) in
                        self.intake.request.groups.iter_mut().zip(&review.groups)
                    {
                        if group.run_directory.is_some() && group.inputs.is_empty() {
                            group.inputs = reviewed.request.inputs.clone();
                            group.run_expanded = reviewed.request.run_expanded;
                        }
                    }
                    self.intake.review = Some(review);
                }
                Err(error) => self.intake.review_error = Some(error),
            }
        }
        if let Some(result) = self.catalog_job.as_mut().and_then(Job::poll) {
            self.catalog_job = None;
            self.deleting_library = false;
            match result {
                Ok(catalog) => {
                    let first_load = !self.loaded;
                    self.query.stale = self
                        .query
                        .result
                        .as_ref()
                        .is_some_and(|result| result.snapshot_id != catalog.snapshot);
                    self.catalog = catalog;
                    self.practice_drafts.retain(|id, draft| {
                        draft.dirty || self.practice_saved.as_ref() == Some(id)
                    });
                    if let Some(id) = &self.practice_saved
                        && self.selected_session.as_ref() == Some(id)
                        && !self
                            .catalog
                            .matching_sessions(&self.search)
                            .iter()
                            .any(|s| &s.id == id)
                    {
                        // An overlapping refresh may already see the committed rename.
                        // Keep selection while the final refresh is still pending.
                        self.search.clear();
                    }
                    if !self.reload_pending
                        && let Some(id) = self.practice_saved.take()
                    {
                        self.practice_drafts.remove(&id);
                    }
                    self.loaded = true;
                    self.reconcile_selection();
                    if first_load
                        && let Some(session) = self.catalog.matching_sessions(&self.search).first()
                    {
                        let id = session.id.clone();
                        self.select_session(id.clone());
                        self.pending_tree_reveal = Some(id);
                    }
                    if self.intake.robot.is_empty()
                        && self.intake.history.is_empty()
                        && !self.intake.running
                    {
                        self.intake.robot = self
                            .catalog
                            .robots
                            .first()
                            .map(|r| r.id.clone())
                            .unwrap_or_default();
                    }
                }
                Err(error) => self.catalog_error = Some(error),
            }
            if self.reload_pending && !self.closing {
                self.reload();
            }
        }
        if let Some(result) = self.mutation.as_mut().and_then(Job::poll) {
            self.mutation = None;
            match result {
                Ok(Mutation::Created(id)) => {
                    let creating_group = self.intake.creating_group.take();
                    if self.catalog.robots.is_empty() {
                        for index in 0..self.intake.request.groups.len() {
                            self.change_group_robot(index, id.clone());
                        }
                    } else if let Some(index) = creating_group {
                        self.change_group_robot(index, id.clone());
                    }
                    self.intake.robot = id;
                    self.review_with_inspection();
                    self.intake.creating = false;
                    self.intake.create_error = None;
                    self.intake.name.clear();
                    self.intake.team.clear();
                    self.reload();
                }
                Ok(Mutation::Imported(outcome)) => {
                    self.intake.running = false;
                    self.intake.executing_paths.clear();
                    self.remove_completed_groups(&outcome);
                    self.intake
                        .history_context
                        .push(std::mem::take(&mut self.intake.executing_context));
                    self.intake.history.push(outcome);
                    self.review_with_inspection();
                    self.reload();
                }
                Err(error) => {
                    if self.intake.running {
                        self.intake.running = false;
                        let mut uncertain = Error::new(
                            "indeterminate",
                            format!(
                                "Publication worker failed; reconcile every source before retrying: {error}"
                            ),
                        );
                        uncertain.details = error.details.clone();
                        let paths = std::mem::take(&mut self.intake.executing_paths);
                        let context = std::mem::take(&mut self.intake.executing_context);
                        self.intake.history.push(ImportBatchOutcome {
                            complete: false,
                            files: paths
                                .into_iter()
                                .enumerate()
                                .map(|(index, path)| {
                                    let mut error = uncertain.clone();
                                    let excluded =
                                        context.get(index).is_some_and(|(_, g)| g.excluded);
                                    if excluded {
                                        error = Error::new("excluded", "Excluded by user");
                                    }
                                    if let Some((group_index, group)) = context.get(index) {
                                        crate::core::import::review::add_group_details(
                                            &mut error,
                                            *group_index,
                                            &group.robot_id,
                                        );
                                    }
                                    crate::core::import::ImportFileResult {
                                        path,
                                        outcome: if excluded {
                                            ImportFileOutcome::NotAttempted { error }
                                        } else {
                                            ImportFileOutcome::Failed { error }
                                        },
                                    }
                                })
                                .collect(),
                        });
                        self.intake.history_context.push(context);
                        self.intake.import_error = Some(uncertain);
                        self.reload(); // A batch can retain earlier committed files.
                    } else {
                        self.intake.create_error = Some(error);
                    }
                }
            }
        }
        if let Some(result) = self.query.job.as_mut().and_then(Job::poll) {
            let elapsed = self.query.job.as_ref().map(|job| job.started.elapsed());
            self.query.job = None;
            match result {
                Ok(data) => {
                    self.query.stale = self.loaded && data.snapshot_id != self.catalog.snapshot;
                    self.query.elapsed = elapsed;
                    self.query.result_sql = self.query.executed_sql.clone();
                    self.query.result_time = model::utc_timestamp();
                    self.query.history_save = data.history_save.clone();
                    self.query.result = Some(data);
                    self.query.error = None;
                    self.query.selected_cell = None;
                    self.query.reset_result_scroll = true;
                }
                Err(error) => {
                    self.query.history_save = error
                        .details
                        .as_ref()
                        .and_then(|d| d.get("history_save"))
                        .and_then(|v| serde_json::from_value(v.clone()).ok());
                    self.query.error = Some(error);
                }
            }
        }
    }
    fn toolbar(&mut self, ui: &mut egui::Ui) {
        egui::Panel::top("toolbar").show(ui, |ui| {
            ui.horizontal(|ui| {
                ui.selectable_value(&mut self.view, View::Catalog, "Catalog");
                ui.selectable_value(&mut self.view, View::Sql, "SQL");
                ui.selectable_value(&mut self.view, View::Log, "Log");
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    ui.menu_button("More", |ui| {
                        if ui.button("Knowledge").clicked() {
                            self.knowledge.visible = true;
                            ui.close();
                        }
                        if ui.button("Library details…").clicked() {
                            self.library_details = true;
                            self.measure_storage();
                            ui.close();
                        }
                    });
                    let label = if self.intake.running {
                        "Importing…"
                    } else if !self.intake.history.is_empty() {
                        "Import result…"
                    } else {
                        "Import logs…"
                    };
                    let response = ui.push_id("import_trigger", |ui| ui.button(label)).inner;
                    self.import_trigger = Some(response.id);
                    if response.clicked() {
                        self.intake.visible = true;
                    }
                    self.sync_button(ui);
                });
            });
            if let Some(message) = self.notice.clone() {
                ui.horizontal_wrapped(|ui| {
                    ui.label(message);
                    if ui.small_button("Dismiss").clicked() {
                        self.notice = None;
                    }
                });
            }
            if self.closing {
                ui.horizontal(|ui| {
                    ui.spinner();
                    ui.label("Stopping work before closing…");
                });
            }
        });
    }
    fn dialogs(&mut self, ctx: &egui::Context) {
        if self.pending_sql.is_some() {
            let response = egui::Modal::new(egui::Id::unique("replace_sql")).show(ctx, |ui| {
                ui.heading("Replace SQL?");
                ui.label("Your edited SQL has not been exported.");
                ui.horizontal(|ui| {
                    if ui.button("Cancel").clicked() {
                        self.pending_sql = None;
                        self.pending_history_id = None;
                    }
                    if ui.button("Replace SQL").clicked() {
                        if let Some(sql) = self.pending_sql.take() {
                            self.query.replace(sql);
                            self.query.source_history_id = self.pending_history_id.take();
                            self.view = View::Sql;
                        }
                    }
                });
            });
            if response.should_close() {
                self.pending_sql = None;
                self.pending_history_id = None;
            }
            if self.pending_sql.is_none() && self.view != View::Sql {
                if let Some(id) = self.dialog_return_focus.take() {
                    ctx.memory_mut(|memory| memory.request_focus(id));
                }
            }
        }
        if self.confirm_exit {
            let response = egui::Modal::new(egui::Id::unique("close_app")).show(ctx, |ui| {
                ui.heading("Close Hawk Scope?");
                if self.query.dirty() {
                    ui.label("Your edited SQL has not been exported.");
                }
                if self.user_work_running() {
                    ui.label("Running work will be cancelled before closing.");
                }
                ui.horizontal(|ui| {
                    if ui.button("Keep working").clicked() {
                        self.confirm_exit = false;
                    }
                    if ui.button("Close").clicked() {
                        self.confirm_exit = false;
                        self.closing = true;
                        self.cancel_all();
                    }
                });
            });
            if response.should_close() {
                self.confirm_exit = false;
            }
            if !self.confirm_exit && !self.closing {
                if let Some(id) = self.dialog_return_focus.take() {
                    ctx.memory_mut(|memory| memory.request_focus(id));
                }
            }
        }
        self.library_window(ctx);
    }
}

fn error_message(ui: &mut egui::Ui, title: &str, error: &Error) {
    ui.colored_label(ui.visuals().error_fg_color, title);
    ui.add(egui::Label::new(&error.message).wrap().selectable(true));
    egui::CollapsingHeader::new("Error details")
        .id_salt((title, &error.code))
        .show(ui, |ui| {
            ui.monospace(&error.code);
            if let Some(details) = &error.details {
                ui.monospace(details.to_string());
            }
        });
}
fn copy_value(ui: &mut egui::Ui, label: &str, value: &str) {
    ui.horizontal(|ui| {
        ui.label(label);
        if ui.small_button("Copy").clicked() {
            ui.ctx().copy_text(value.to_owned());
        }
    });
    ui.add(
        egui::Label::new(RichText::new(value).monospace())
            .wrap()
            .selectable(true),
    );
}

/// Table cells own selection and keyboard interaction; labels only render data.
fn table_value(ui: &mut egui::Ui, text: impl Into<RichText>) -> egui::Response {
    let mut text = text.into();
    if ui.response().has_focus() {
        text = text.underline();
    }
    ui.add(egui::Label::new(text).truncate().selectable(false))
}

impl eframe::App for Desktop {
    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        self.main_ui(ui);
    }
}

impl Desktop {
    fn main_ui(&mut self, ui: &mut egui::Ui) {
        let ctx = ui.ctx().clone();
        self.poll();
        if ctx.input(|i| i.viewport().close_requested()) && !self.closing {
            ctx.send_viewport_cmd(egui::ViewportCommand::CancelClose);
            if self.query.dirty() || self.user_work_running() {
                self.dialog_return_focus = ctx.memory(|memory| memory.focused());
                self.confirm_exit = true;
            } else {
                self.closing = true;
                self.cancel_all();
            }
        }
        if self.closing {
            self.cancel_all();
            ctx.send_viewport_cmd(if self.any_busy() {
                egui::ViewportCommand::CancelClose
            } else {
                egui::ViewportCommand::Close
            });
        }
        let drops = ctx.input(|i| i.raw.dropped_files.clone());
        if !self.loaded {
            self.startup_view(ui);
            if self.any_busy() || self.closing {
                ctx.request_repaint_after(Duration::from_millis(50));
            }
            return;
        }
        if self.closing {
            ui.disable();
        }
        if !self.closing && !drops.is_empty() {
            self.add_imports(drops.iter().map(|drop| drop.path().to_path_buf()).collect());
        }
        if !self.closing && ctx.input(|i| !i.raw.hovered_files.is_empty()) {
            ui.group(|ui| {
                ui.heading(if self.mutation.is_some() {
                    "Wait for the current import to finish before dropping more files"
                } else {
                    "Drop logs to import"
                });
            });
        }
        self.toolbar(ui);
        match self.view {
            View::Catalog => self.catalog_view(ui),
            View::Sql => self.query_view(ui),
            View::Log => self.log_view(ui),
        }
        self.import_window(&ctx);
        self.signal_window(&ctx);
        self.history_window(&ctx);
        self.knowledge_window(&ctx);
        self.sync_window(&ctx);
        self.dialogs(&ctx);
        if self.any_busy() || self.closing {
            ctx.request_repaint_after(Duration::from_millis(50));
        }
    }
}
impl Drop for Desktop {
    fn drop(&mut self) {
        self.cancel_all();
    }
}
pub fn run(library: Library) -> Result<()> {
    eframe::run_native(
        "Hawk Scope",
        eframe::NativeOptions {
            viewport: egui::ViewportBuilder::default()
                .with_drag_and_drop(true)
                .with_inner_size([1160.0, 800.0])
                .with_min_inner_size([800.0, 560.0]),
            ..Default::default()
        },
        Box::new(move |_| Ok(Box::new(Desktop::new(library)))),
    )
    .map_err(|error| Error::new("desktop", error))
}

#[cfg(test)]
mod tests;
