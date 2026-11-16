use super::*;
use crate::core::knowledge::{InspectFilter, Inspection, Scope, Status};

#[derive(Default)]
pub(super) struct Knowledge {
    pub visible: bool,
    pub filter: InspectFilter,
    pub selected: Option<String>,
    pub loaded: Option<Inspection>,
    loaded_filter: Option<InspectFilter>,
    pub error: Option<Error>,
    message: Option<String>,
    job: Option<Job<Inspection>>,
    retired: Vec<Job<Inspection>>,
}
impl Knowledge {
    pub fn cancel(&self) {
        for job in self.job.iter().chain(self.retired.iter()) {
            job.cancel();
        }
    }
    pub fn busy(&self) -> bool {
        self.job.is_some() || !self.retired.is_empty()
    }
    fn retire(&mut self) {
        if let Some(job) = self.job.take() {
            job.cancel();
            self.retired.push(job);
        }
    }
    pub fn reset(&mut self) {
        self.retire();
        self.visible = false;
        self.filter = Default::default();
        self.selected = None;
        self.loaded = None;
        self.loaded_filter = None;
        self.error = None;
        self.message = None;
    }
    pub fn search(&mut self, library: &Library) {
        self.retire();
        self.error = None;
        self.message = None;
        let library = library.clone();
        let filter = self.filter.clone();
        let selected = self.selected.clone();
        self.job = Some(Job::start(120, move |c| {
            library.knowledge_inspect(&filter, selected.as_deref(), &c)
        }));
    }
    pub fn inspect(&mut self, library: &Library, id: String) {
        self.selected = Some(id);
        if let Some(loaded) = &mut self.loaded {
            loaded.selected = None;
        }
        self.search(library);
    }
    pub fn poll(&mut self) {
        // Superseded workers are never polled for publication, and only joined after exit.
        self.retired
            .retain(|job| !job.handle.as_ref().is_none_or(|h| h.is_finished()));
        if let Some(result) = self.job.as_mut().and_then(Job::poll) {
            self.job = None;
            match result {
                Ok(loaded) => {
                    if self.selected.is_some() && loaded.selected.is_none() {
                        self.selected = None;
                        self.message =
                            Some("Selected note no longer matches or is unavailable.".into());
                    }
                    self.loaded = Some(loaded);
                    self.loaded_filter = Some(self.filter.clone());
                }
                Err(error) => self.error = Some(error),
            }
        }
    }
}
fn scope_label(scope: &Option<Scope>, catalog: &Catalog) -> String {
    match scope {
        None | Some(Scope::Global) => "All knowledge".into(),
        Some(Scope::Robot { robot_id }) => catalog.robot_label(robot_id),
        Some(Scope::Season { season }) => format!("Season {season}"),
    }
}
fn selectable_text(ui: &mut egui::Ui, text: &str) {
    ui.add(egui::Label::new(text).wrap().selectable(true));
}
impl Desktop {
    pub(super) fn knowledge_window(&mut self, ctx: &egui::Context) {
        if !self.knowledge.visible {
            return;
        }
        if self.knowledge.loaded.is_none()
            && self.knowledge.error.is_none()
            && self.knowledge.job.is_none()
        {
            self.knowledge.search(&self.library);
        }
        let mut visible = true;
        egui::Window::new("Knowledge")
            .open(&mut visible)
            .default_size([700.0, 600.0])
            .resizable(true)
            .show(ctx, |ui| {
                let viewer = &mut self.knowledge;
                let before = viewer.filter.clone();
                ui.horizontal(|ui| {
                    let label = ui.label("Search");
                    ui.text_edit_singleline(&mut viewer.filter.text)
                        .labelled_by(label.id);
                    if ui.button("Refresh").clicked() {
                        viewer.search(&self.library);
                    }
                });
                ui.horizontal(|ui| {
                    ui.label("Applies to");
                    egui::ComboBox::from_id_salt("knowledge_scope")
                        .selected_text(scope_label(&viewer.filter.scope, &self.catalog))
                        .show_ui(ui, |ui| {
                            ui.selectable_value(&mut viewer.filter.scope, None, "All knowledge");
                            for robot in &self.catalog.robots {
                                ui.selectable_value(
                                    &mut viewer.filter.scope,
                                    Some(Scope::Robot {
                                        robot_id: robot.id.clone(),
                                    }),
                                    self.catalog.robot_label(&robot.id),
                                );
                            }
                            let mut seasons: Vec<i32> = self
                                .catalog
                                .robots
                                .iter()
                                .filter_map(|r| r.season.parse().ok())
                                .collect();
                            if let Some(loaded) = &viewer.loaded {
                                seasons.extend(&loaded.seasons);
                            }
                            seasons.sort_unstable();
                            seasons.dedup();
                            for season in seasons {
                                ui.selectable_value(
                                    &mut viewer.filter.scope,
                                    Some(Scope::Season { season }),
                                    format!("Season {season}"),
                                );
                            }
                        });
                });
                if before != viewer.filter {
                    viewer.search(&self.library);
                }
                egui::ScrollArea::vertical()
                    .id_salt("knowledge_body")
                    .max_height(ui.available_height())
                    .show(ui, |ui| {
                        if viewer.job.is_some() {
                            ui.horizontal(|ui| {
                                ui.spinner();
                                ui.label("Loading knowledge…");
                            });
                        }
                        if let Some(error) = &viewer.error {
                            error_message(ui, "Could not load knowledge", error);
                            ui.label("Check library access and compatibility, then retry.");
                            if ui.button("Retry").clicked() {
                                viewer.search(&self.library);
                            }
                        }
                        if let Some(message) = &viewer.message {
                            ui.label(message);
                        }
                        let stale = viewer.job.is_some()
                            || viewer.error.is_some()
                            || viewer.loaded_filter.as_ref() != Some(&viewer.filter);
                        let mut inspect = None;
                        if let Some(loaded) = &viewer.loaded {
                            if stale {
                                let context = viewer.loaded_filter.as_ref().unwrap();
                                selectable_text(
                                    ui,
                                    &format!(
                                        "Last loaded · {} · Search: {}",
                                        scope_label(&context.scope, &self.catalog),
                                        context.text
                                    ),
                                );
                            }
                            if loaded.matches.records.is_empty() {
                                ui.label(if loaded.has_knowledge {
                                    "No matching knowledge"
                                } else {
                                    "No knowledge"
                                });
                            }
                            egui::ScrollArea::vertical()
                                .id_salt("knowledge_list")
                                .max_height(160.0)
                                .show(ui, |ui| {
                                    for record in &loaded.matches.records {
                                        let id = record["id"].as_str().unwrap_or_default();
                                        if ui
                                            .add_enabled(
                                                !stale,
                                                egui::Button::selectable(
                                                    viewer.selected.as_deref() == Some(id),
                                                    record["title"].as_str().unwrap_or_default(),
                                                ),
                                            )
                                            .clicked()
                                        {
                                            inspect = Some(id.to_owned());
                                        }
                                    }
                                });
                            if loaded.matches.more {
                                ui.label(
                                    "Showing first 100 matches. Narrow the search to see others.",
                                );
                            }
                            if let Some(note) = &loaded.selected {
                                ui.separator();
                                ui.heading(&note.input.title);
                                selectable_text(
                                    ui,
                                    &format!(
                                        "{} · {}",
                                        match note.input.status {
                                            Status::Inferred => "Inferred",
                                            Status::Confirmed => "Confirmed",
                                        },
                                        match &note.input.scope {
                                            Scope::Global => "Global".into(),
                                            scope =>
                                                scope_label(&Some(scope.clone()), &self.catalog),
                                        }
                                    ),
                                );
                                selectable_text(ui, &note.input.claim);
                                selectable_text(
                                    ui,
                                    &format!("Assumptions and limits: {}", note.input.limits),
                                );
                                selectable_text(
                                    ui,
                                    &format!("Applicability: {}", note.input.applicability_basis),
                                );
                                selectable_text(
                                    ui,
                                    &format!(
                                        "Revision {} · Created {} · Updated {} (Unix milliseconds)",
                                        note.revision, note.created_at, note.updated_at
                                    ),
                                );
                                ui.label(
                                    "Retained evidence · Historical capture, not freshly verified",
                                );
                                for (index, source) in note.input.evidence.iter().enumerate() {
                                    ui.separator();
                                    selectable_text(
                                        ui,
                                        &format!("Source {}: {:?}", index + 1, source.kind),
                                    );
                                    selectable_text(ui, &source.excerpt);
                                    selectable_text(
                                        ui,
                                        &format!(
                                            "Attribution: {} · Captured: {}",
                                            source.attribution, source.captured_at
                                        ),
                                    );
                                    selectable_text(
                                        ui,
                                        &format!("Source limits: {}", source.limits),
                                    );
                                    if let Some(reference) = &source.reference {
                                        selectable_text(
                                            ui,
                                            &format!("Original reference: {reference}"),
                                        );
                                    }
                                    if let Some(telemetry) = &source.telemetry {
                                        selectable_text(
                                            ui,
                                            &format!(
                                                "Original outcome: {} · Complete: {} · {}",
                                                telemetry.outcome,
                                                telemetry.complete,
                                                if telemetry.is_excerpt {
                                                    "Retained excerpt"
                                                } else {
                                                    "Retained result"
                                                }
                                            ),
                                        );
                                        selectable_text(
                                            ui,
                                            &format!("Original limits: {}", telemetry.limits),
                                        );
                                        selectable_text(
                                            ui,
                                            &format!("Executed SQL: {}", telemetry.sql),
                                        );
                                    }
                                }
                                if let Some(confirmation) = &note.input.confirmation {
                                    ui.separator();
                                    selectable_text(
                                        ui,
                                        &format!("Confirmation: {}", confirmation.statement),
                                    );
                                    selectable_text(
                                        ui,
                                        &format!(
                                            "Confirmed by {} · {}",
                                            confirmation.attribution, confirmation.confirmed_at
                                        ),
                                    );
                                }
                                ui.label("Complete record and exact typed values");
                                // Complete serialized record preserves every evidence field and exact typed value.
                                // Read-only TextEdit supplies selection, copying and keyboard navigation.
                                let evidence = serde_json::to_string_pretty(note)
                                    .expect("Note is serializable");
                                egui::ScrollArea::both()
                                    .id_salt("knowledge_evidence")
                                    .max_height(300.0)
                                    .show(ui, |ui| {
                                        ui.add(
                                            egui::TextEdit::multiline(&mut evidence.as_str())
                                                .code_editor()
                                                .desired_width(f32::INFINITY),
                                        );
                                    });
                            }
                        }
                        if let Some(id) = inspect {
                            viewer.inspect(&self.library, id);
                        }
                    });
            });
        self.knowledge.visible = visible;
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn empty() -> Inspection {
        Inspection {
            matches: crate::core::knowledge::SearchResult {
                records: vec![],
                more: false,
            },
            has_knowledge: false,
            seasons: vec![],
            selected: None,
        }
    }
    #[test]
    fn knowledge_obsolete_workers_never_publish_or_block_replacement() {
        let dir = tempfile::tempdir().unwrap();
        let library = Library::open(dir.path()).unwrap();
        library
            .create_robot("Fixture", 2026, None, &Control::default())
            .unwrap();
        let (release, wait) = mpsc::channel();
        let mut viewer = Knowledge::default();
        viewer.job = Some(Job::start(120, move |_| {
            wait.recv().unwrap();
            Err(Error::new("obsolete", "Old read"))
        }));
        viewer.filter.text = "latest".into();
        viewer.search(&library);
        assert_eq!(viewer.retired.len(), 1);
        let deadline = Instant::now() + Duration::from_secs(10);
        while viewer.job.is_some() {
            viewer.poll();
            assert!(Instant::now() < deadline);
            std::thread::sleep(Duration::from_millis(5));
        }
        assert!(viewer.loaded.is_some());
        release.send(()).unwrap();
        while viewer.busy() {
            viewer.poll();
            assert!(Instant::now() < deadline);
            std::thread::sleep(Duration::from_millis(5));
        }
        assert!(viewer.error.is_none());
        assert_eq!(viewer.loaded_filter.as_ref().unwrap().text, "latest");
        viewer.job = Some(Job::start(120, |_| Ok(empty())));
        viewer.reset();
        assert!(viewer.loaded.is_none());
        while viewer.busy() {
            viewer.poll();
            std::thread::sleep(Duration::from_millis(5));
        }
        assert!(viewer.loaded.is_none());
    }
}
