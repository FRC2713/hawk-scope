use super::*;

impl Desktop {
    pub(super) fn import_window(&mut self, ctx: &egui::Context) {
        if !self.intake.visible {
            return;
        }
        let mut visible = true;
        let response = egui::Window::new("Import log")
            .enabled(!self.closing)
            .id(egui::Id::unique("import_window"))
            .open(&mut visible)
            .collapsible(false)
            .default_width(480.0)
            .resizable(true)
            .show(ctx, |ui| {
                egui::ScrollArea::vertical()
                    .max_height((ctx.content_rect().height() - 100.0).max(200.0))
                    .show(ui, |ui| self.import_content(ui));
            });
        self.intake.visible &= visible;
        if response.is_some()
            && self.pending_sql.is_none()
            && !self.confirm_exit
            && !egui::Popup::is_any_open(ctx)
            && ctx.input_mut(|input| input.consume_key(egui::Modifiers::NONE, egui::Key::Escape))
        {
            self.intake.visible = false;
        }
        if !self.intake.visible
            && let Some(id) = self.import_trigger
        {
            ctx.memory_mut(|memory| memory.request_focus(id));
        }
    }

    pub(super) fn import_content(&mut self, ui: &mut egui::Ui) {
        ui.heading("Review import batch");
        ui.weak("Each loose file is separate. Only selected run directories share a recording; clocks are not aligned.");
        let mut changed = false;
        let mut robot_change = None;
        let mut create = None;
        let editing = self.mutation.is_none() && !self.intake.creating;
        for (heading, category) in [
            ("Decisions required", ReviewState::Decision),
            ("Ready", ReviewState::Ready),
            ("Excluded", ReviewState::Excluded),
        ] {
            ui.separator();
            ui.strong(heading);
            let mut count = 0;
            for (index, group) in self.intake.request.groups.iter_mut().enumerate() {
                let review = self
                    .intake
                    .review
                    .as_ref()
                    .and_then(|r| r.groups.get(index));
                let state = review.map(|r| &r.state).unwrap_or(if group.excluded {
                    &ReviewState::Excluded
                } else {
                    &ReviewState::Decision
                });
                if *state != category {
                    continue;
                }
                count += 1;
                ui.push_id(index, |ui| {
                    ui.group(|ui| {
                        let path = group
                            .run_directory
                            .as_ref()
                            .or_else(|| group.inputs.first());
                        if let Some(path) = path {
                            ui.strong(path.file_name().unwrap_or_default().to_string_lossy());
                            ui.label(path.display().to_string());
                        }
                        if group.run_directory.is_some() {
                            ui.weak("Declared Hoot run · one recording");
                        }
                        if let Some(review) = review {
                            for reason in &review.reasons {
                                ui.label(reason);
                            }
                            for file in &review.files {
                                if let Some(evidence) = &file.evidence {
                                    egui::CollapsingHeader::new("Hoot header evidence")
                                        .id_salt(&file.path)
                                        .show(ui, |ui| {
                                            ui.weak("Header timestamps are provenance only; clocks are not aligned.");
                                            ui.add(egui::Label::new(serde_json::to_string_pretty(evidence).unwrap_or_default()).wrap().selectable(true));
                                        });
                                }
                                if group.run_directory.is_some() {
                                    ui.label(file.path.display().to_string());
                                }
                                if file.duplicate {
                                    ui.weak(
                                        "Already imported for this robot; retry skips these bytes.",
                                    );
                                }
                                for owner in &file.owners {
                                    ui.label(format!(
                                        "Content owner or pending destination: {}",
                                        self.catalog.robot_label(owner)
                                    ));
                                }
                            }
                        }
                        ui.add_enabled_ui(editing, |ui| {
                            changed |= ui
                                .checkbox(&mut group.excluded, "Exclude this group")
                                .changed();
                            if group.excluded {
                                return;
                            }
                            ui.horizontal(|ui| {
                                ui.label("Robot");
                                egui::ComboBox::from_id_salt("robot")
                                    .selected_text(if group.robot_id.is_empty() {
                                        "Choose a robot".into()
                                    } else {
                                        self.catalog.robot_label(&group.robot_id)
                                    })
                                    .show_ui(ui, |ui| {
                                        for robot in &self.catalog.robots {
                                            if ui
                                                .selectable_label(
                                                    group.robot_id == robot.id,
                                                    self.catalog.robot_label(&robot.id),
                                                )
                                                .clicked()
                                            {
                                                robot_change = Some((index, robot.id.clone()));
                                            }
                                        }
                                        if ui.button("Create robot…").clicked() {
                                            create = Some(index);
                                            ui.close();
                                        }
                                    });
                            });
                            ui.label("Session destination");
                            let mut mode = match group.destination {
                                Some(ImportDestination::CreateSession { .. }) => 1,
                                Some(ImportDestination::AttachSession { .. }) => 2,
                                None => 0,
                            };
                            let old_mode = mode;
                            egui::ComboBox::from_id_salt("destination")
                                .selected_text(match mode {
                                    1 => "Create session",
                                    2 => "Attach to session",
                                    _ => "Choose destination / WPILog automatic",
                                })
                                .show_ui(ui, |ui| {
                                    ui.selectable_value(
                                        &mut mode,
                                        0,
                                        "WPILog automatic / unresolved Hoot",
                                    );
                                    ui.selectable_value(&mut mode, 1, "Create session");
                                    ui.selectable_value(&mut mode, 2, "Attach to session");
                                });
                            if mode != old_mode {
                                changed = true;
                                group.destination = match mode {
                                    1 => Some(ImportDestination::CreateSession {
                                        label: path
                                            .and_then(|p| p.file_stem())
                                            .unwrap_or_default()
                                            .to_string_lossy()
                                            .into_owned(),
                                    }),
                                    2 => Some(ImportDestination::AttachSession {
                                        session_id: String::new(),
                                    }),
                                    _ => None,
                                };
                            }
                            match &mut group.destination {
                                Some(ImportDestination::CreateSession { label }) => {
                                    changed |= ui.add(egui::TextEdit::singleline(label).id(egui::Id::unique(("batch_session_label", index)))).changed();
                                }
                                Some(ImportDestination::AttachSession { session_id }) => {
                                    egui::ComboBox::from_id_salt("session")
                                        .selected_text(
                                            self.catalog
                                                .session(session_id)
                                                .map(|s| s.title())
                                                .unwrap_or_else(|| "Choose session".into()),
                                        )
                                        .show_ui(ui, |ui| {
                                            for session in self
                                                .catalog
                                                .sessions
                                                .iter()
                                                .filter(|s| s.robot == group.robot_id)
                                            {
                                                changed |= ui
                                                    .selectable_value(
                                                        session_id,
                                                        session.id.clone(),
                                                        session.title(),
                                                    )
                                                    .changed();
                                            }
                                        });
                                }
                                None => {}
                            }
                            let conflict = review.is_some_and(|r| {
                                r.files.iter().any(|file| {
                                    !file.duplicate
                                        && file.owners.iter().any(|owner| owner != &group.robot_id)
                                })
                            });
                            if conflict || group.allow_additional_robot_for.is_some() {
                                let mut allow = group.allow_additional_robot_for.as_ref()
                                    == Some(&group.robot_id);
                                if ui
                                    .checkbox(&mut allow, "Import under this robot too")
                                    .changed()
                                {
                                    group.allow_additional_robot_for =
                                        allow.then(|| group.robot_id.clone());
                                    changed = true;
                                }
                            }
                        });
                    });
                });
            }
            if count == 0 {
                ui.weak("None");
            }
        }
        if let Some((index, robot)) = robot_change {
            self.change_group_robot(index, robot);
            changed = true;
        }
        if let Some(index) = create {
            self.intake.creating = true;
            self.intake.creating_group = Some(index);
            self.intake.focus_name = true;
            self.intake.create_error = None;
        }
        if changed {
            self.schedule_review();
        }
        if self.intake.creating {
            self.robot_form(ui);
        }
        if self.intake.review_job.is_some() {
            ui.horizontal(|ui| {
                ui.spinner();
                ui.label("Reviewing files and ownership…");
                if ui.button("Cancel review").clicked() {
                    self.retire_review();
                    self.intake.review_due = None;
                    self.intake.review_error = Some(Error::new(
                        "cancelled",
                        "Review cancelled. Refresh review to continue.",
                    ));
                }
            });
        }
        if let Some(error) = &self.intake.review_error {
            error_message(ui, "Could not review batch", error);
        }
        if let Some(error) = &self.intake.import_error {
            error_message(ui, "Import failed", error);
        }
        self.import_outcomes(ui);
        ui.separator();
        if self.intake.running {
            if let Some(job) = &self.mutation {
                ui.horizontal(|ui| {
                    ui.spinner();
                    ui.label(if job.cancelling() {
                        "Cancelling…".into()
                    } else {
                        format!("Importing · {:.0}s", job.started.elapsed().as_secs_f32())
                    });
                    if ui
                        .add_enabled(!job.cancelling(), egui::Button::new("Cancel import"))
                        .clicked()
                    {
                        job.cancel();
                    }
                });
            }
            return;
        }
        if self.intake.creating {
            return;
        }
        let uncertain = self.has_uncertain_import();
        if uncertain {
            ui.label("Import outcome uncertain. Verify committed sources in the catalog before starting a new batch.");
            if ui
                .button("I checked committed sources; start new batch")
                .clicked()
            {
                self.acknowledge_checked_sources();
                return;
            }
        }
        let ready = self.intake.review.as_ref().is_some_and(|review| {
            review
                .groups
                .iter()
                .any(|group| matches!(group.state, ReviewState::Ready))
        });
        ui.horizontal_wrapped(|ui| {
            if !uncertain
                && ui
                    .add_enabled(
                        ready && self.intake.review_job.is_none() && self.mutation.is_none(),
                        egui::Button::new(if self.intake.history.is_empty() {
                            "Import ready groups"
                        } else {
                            "Retry ready groups"
                        }),
                    )
                    .clicked()
            {
                self.start_batch_import();
            }
            if ui
                .add_enabled(self.mutation.is_none(), egui::Button::new("Add files…"))
                .clicked()
            {
                self.pick_import();
            }
            if ui
                .add_enabled(
                    self.mutation.is_none(),
                    egui::Button::new("Choose run directory…"),
                )
                .clicked()
            {
                self.pick_run();
            }
            if ui.button("Refresh review").clicked() {
                self.refresh_review();
            }
            if ui.button("Hide").clicked() {
                self.intake.visible = false;
            }
            if ui.button("New batch").clicked() {
                self.reset_intake();
            }
        });
    }
    pub(super) fn has_uncertain_import(&self) -> bool {
        self.intake.import_error.as_ref().is_some_and(|error| error.code == "indeterminate") || self.intake.history.iter().any(|batch| batch.files.iter().any(|file| matches!(&file.outcome,
            ImportFileOutcome::Failed { error } | ImportFileOutcome::NotAttempted { error } if error.code == "indeterminate")))
    }
    pub(super) fn start_batch_import(&mut self) {
        if self.intake.review_job.is_some()
            || self.intake.review_due.is_some()
            || self.mutation.is_some()
            || self.has_uncertain_import()
        {
            return;
        }
        let Some(review) = &self.intake.review else {
            return;
        };
        let request = ImportBatchRequest {
            groups: review
                .groups
                .iter()
                .map(|group| group.request.clone())
                .collect(),
        };
        let library = self.library.clone();
        self.intake.executing_paths = request
            .groups
            .iter()
            .flat_map(|group| {
                if group.inputs.is_empty() {
                    group.run_directory.iter().cloned().collect()
                } else {
                    group.inputs.clone()
                }
            })
            .collect();
        self.intake.executing_context = request
            .groups
            .iter()
            .enumerate()
            .flat_map(|(index, group)| {
                let count = if group.inputs.is_empty() {
                    usize::from(group.run_directory.is_some())
                } else {
                    group.inputs.len()
                };
                let mut context = group.clone();
                context.inputs.clear();
                std::iter::repeat_n((index, context), count)
            })
            .collect();
        self.intake.running = true;
        self.intake.import_error = None;
        self.mutation = Some(Job::start(1800, move |control| {
            Ok(Mutation::Imported(
                library.execute_reviewed_batch_with_progress(&request, &control, |_, _| Ok(())),
            ))
        }));
    }
    fn source_session(&self, outcome: &ImportOutcome) -> Option<String> {
        let source = self
            .catalog
            .sources
            .iter()
            .find(|source| source.id == outcome.source_id)?;
        let session = self.catalog.session(&source.session)?;
        (session.robot == outcome.robot_id).then(|| session.id.clone())
    }
    #[cfg(test)]
    pub(super) fn imported_session(&self) -> Option<String> {
        self.intake
            .history
            .last()?
            .files
            .iter()
            .find_map(|file| match &file.outcome {
                ImportFileOutcome::Completed { data } => self.source_session(data),
                _ => None,
            })
    }
    fn import_outcomes(&mut self, ui: &mut egui::Ui) {
        let mut open = None;
        for (index, batch) in self.intake.history.iter().enumerate() {
            egui::CollapsingHeader::new(format!("Attempt {} · per-file results", index + 1))
                .default_open(true)
                .show(ui, |ui| {
                    for (file_index, file) in batch.files.iter().enumerate() {
                        ui.group(|ui| {
                            ui.label(file.path.display().to_string());
                            if let Some((group_index, group)) = self
                                .intake
                                .history_context
                                .get(index)
                                .and_then(|c| c.get(file_index))
                            {
                                let destination = match &group.destination {
                                    Some(ImportDestination::CreateSession { label }) => {
                                        format!("New session: {label}")
                                    }
                                    Some(ImportDestination::AttachSession { session_id }) => {
                                        format!(
                                            "Attach to: {}",
                                            self.catalog
                                                .session(session_id)
                                                .map(|s| s.title())
                                                .unwrap_or_else(|| session_id.clone())
                                        )
                                    }
                                    None => "Automatic session".into(),
                                };
                                ui.label(format!(
                                    "Group {} - {} - {destination}",
                                    group_index + 1,
                                    self.catalog.robot_label(&group.robot_id)
                                ));
                            }
                            match &file.outcome {
                                ImportFileOutcome::Completed { data } => {
                                    ui.strong(if data.status == "duplicate_skipped" {
                                        "Already imported — no data added"
                                    } else {
                                        "Imported"
                                    });
                                    ui.label(format!(
                                        "{} · {} observations",
                                        self.catalog.robot_label(&data.robot_id),
                                        data.observations
                                    ));
                                    let session = self.source_session(data);
                                    if ui
                                        .add_enabled(
                                            session.is_some(),
                                            egui::Button::new("Open session"),
                                        )
                                        .clicked()
                                    {
                                        open = session;
                                    }
                                }
                                ImportFileOutcome::Failed { error } => {
                                    error_message(ui, import_status(error), error)
                                }
                                ImportFileOutcome::NotAttempted { error } => {
                                    ui.strong("Not attempted");
                                    ui.label(&error.message);
                                }
                            }
                        });
                    }
                });
        }
        if let Some(session) = open {
            self.reveal_session(session);
            self.view = View::Catalog;
            self.intake.visible = false;
        }
    }
    fn robot_form(&mut self, ui: &mut egui::Ui) {
        ui.separator();
        ui.strong("Create robot");
        ui.add_enabled_ui(self.mutation.is_none(), |ui| {
            egui::Grid::new("robot_form").num_columns(2).show(ui, |ui| {
                ui.label("Name");
                let name =
                    ui.add(egui::TextEdit::singleline(&mut self.intake.name).desired_width(250.0));
                if self.intake.focus_name {
                    name.request_focus();
                    self.intake.focus_name = false;
                }
                ui.end_row();
                ui.label("Season");
                ui.add(egui::DragValue::new(&mut self.intake.season).range(1900..=9999));
                ui.end_row();
                ui.label("Team (optional)");
                ui.add(egui::TextEdit::singleline(&mut self.intake.team).desired_width(100.0));
                ui.end_row();
            });
        });
        let duplicate = self.catalog.robots.iter().any(|robot| {
            robot.name.eq_ignore_ascii_case(self.intake.name.trim())
                && robot.season == self.intake.season.to_string()
        });
        if duplicate {
            ui.label("This name and season already exist. Creating adds a separate robot.");
        }
        if let Some(error) = &self.intake.create_error {
            error_message(ui, "Could not create robot", error);
        }
        ui.horizontal(|ui| {
            if let Some(job) = &self.mutation {
                ui.spinner();
                ui.label(if job.cancelling() {
                    "Cancelling…"
                } else {
                    "Creating robot…"
                });
                if ui
                    .add_enabled(!job.cancelling(), egui::Button::new("Cancel"))
                    .clicked()
                {
                    job.cancel();
                }
            } else {
                if ui.button("Create robot").clicked() {
                    self.submit_robot();
                }
                if ui.button("Cancel").clicked() {
                    self.cancel_robot_form();
                }
            }
        });
    }
    pub(super) fn cancel_robot_form(&mut self) {
        self.intake.creating = false;
        self.intake.creating_group = None;
        self.intake.create_error = None;
    }
    pub(super) fn submit_robot(&mut self) {
        let name = self.intake.name.trim().to_owned();
        if name.is_empty() {
            self.intake.create_error = Some(Error::new("invalid_arguments", "Enter a robot name."));
            return;
        }
        let team = if self.intake.team.trim().is_empty() {
            None
        } else {
            match self.intake.team.trim().parse::<i32>() {
                Ok(team) if team > 0 => Some(team),
                _ => {
                    self.intake.create_error = Some(Error::new(
                        "invalid_arguments",
                        "Team must be a positive integer.",
                    ));
                    return;
                }
            }
        };
        let season = self.intake.season;
        let library = self.library.clone();
        self.intake.create_error = None;
        self.mutation = Some(Job::start(120, move |control| {
            library
                .create_robot(&name, season, team, &control)
                .map(Mutation::Created)
        }));
    }
}
fn import_status(error: &Error) -> &'static str {
    match error.code.as_str() {
        "required_choice" => "Robot or session choice required",
        "cancelled" => "Import cancelled",
        "timeout" => "Import timed out",
        "indeterminate" => "Import outcome uncertain",
        _ => "Import failed",
    }
}
