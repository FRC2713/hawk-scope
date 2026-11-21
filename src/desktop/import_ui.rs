use super::*;

impl Desktop {
    fn import_progress(&mut self, ui: &mut egui::Ui) {
        if self.intake.running {
            if let Some(job) = &self.mutation {
                ui.horizontal(|ui| {
                    ui.spinner();
                    let cancelling = job.cancelling();
                    let _status = ui.label(if cancelling {
                        "Cancelling…"
                    } else {
                        "Importing logs"
                    });
                    #[cfg(feature = "lifecycle-benchmark")]
                    if cancelling && ui.clip_rect().contains_rect(_status.rect) {
                        ui.ctx().data_mut(|data| {
                            data.insert_temp(egui::Id::unique("benchmark_cancel_feedback"), true)
                        });
                    }
                    ui.label(format!("{:.0}s", job.started.elapsed().as_secs_f32()));
                    let cancel =
                        ui.add_enabled(!job.cancelling(), egui::Button::new("Cancel import"));
                    #[cfg(feature = "lifecycle-benchmark")]
                    ui.ctx().data_mut(|data| {
                        data.insert_temp(egui::Id::unique("benchmark_cancel_import"), cancel.rect)
                    });
                    if cancel.clicked() {
                        #[cfg(feature = "lifecycle-benchmark")]
                        {
                            let phase = self
                                .intake
                                .progress
                                .lock()
                                .unwrap()
                                .first()
                                .copied()
                                .flatten();
                            ui.ctx().data_mut(|data| {
                                data.insert_temp(egui::Id::unique("benchmark_cancel_phase"), phase)
                            });
                        }
                        job.cancel();
                        ui.ctx().request_repaint();
                    }
                });
                if let Ok(progress) = self.intake.progress.lock() {
                    let completed = progress
                        .iter()
                        .filter(|phase| matches!(phase, Some(ImportPhase::Completed)))
                        .count();
                    let failed = progress
                        .iter()
                        .filter(|phase| matches!(phase, Some(ImportPhase::Failed)))
                        .count();
                    ui.label(format!(
                        "{completed} imported or already present · {failed} failed"
                    ));
                    if let Some((index, phase)) =
                        progress.iter().enumerate().find_map(|(i, phase)| {
                            phase
                                .filter(|phase| {
                                    !matches!(
                                        phase,
                                        ImportPhase::Checking
                                            | ImportPhase::Completed
                                            | ImportPhase::Failed
                                            | ImportPhase::NotAttempted
                                    )
                                })
                                .map(|phase| (i, phase))
                        })
                    {
                        let name = self
                            .intake
                            .executing_paths
                            .get(index)
                            .and_then(|path| path.file_name())
                            .unwrap_or_default()
                            .to_string_lossy();
                        ui.label(format!("File {} of {} · {name}", index + 1, progress.len()));
                        show_phase(ui, phase);
                    } else {
                        ui.label("Checking files");
                    }
                }
            }
        } else if self.intake.review_job.is_some() || self.intake.review_due.is_some() {
            ui.horizontal(|ui| {
                ui.spinner();
                ui.label("Checking files");
            });
        } else if let Some(batch) = self.intake.history.last() {
            if batch.files.iter().any(|file| {
                matches!(&file.outcome,
                ImportFileOutcome::Failed { error } | ImportFileOutcome::NotAttempted { error }
                if error.code == "cancelled")
            }) {
                let _status = ui.label("Import cancelled");
                #[cfg(feature = "lifecycle-benchmark")]
                if ui.clip_rect().contains_rect(_status.rect) {
                    ui.ctx().data_mut(|data| {
                        data.insert_temp(egui::Id::unique("benchmark_cancel_feedback"), true)
                    });
                }
            }
            let completed = batch
                .files
                .iter()
                .filter(|file| matches!(file.outcome, ImportFileOutcome::Completed { .. }))
                .count();
            let failed = batch
                .files
                .iter()
                .filter(|file| matches!(file.outcome, ImportFileOutcome::Failed { .. }))
                .count();
            ui.label(format!(
                "{completed} imported or already present · {failed} failed · {} not attempted",
                batch.files.len() - completed - failed
            ));
        }
        if let Some(notice) = &self.notice {
            ui.label(notice);
        }
    }

    fn file_progress(&self, ui: &mut egui::Ui, group_index: usize, file_index: usize) {
        if !self.intake.running {
            return;
        }
        if let Ok(progress) = self.intake.progress.lock() {
            if let Some((index, _)) = self
                .intake
                .executing_context
                .iter()
                .enumerate()
                .filter(|(_, (executing_group, _))| *executing_group == group_index)
                .nth(file_index)
            {
                ui.horizontal(|ui| {
                    if let Some(phase) = progress.get(index).copied().flatten() {
                        show_phase(ui, phase);
                    } else {
                        ui.label("Waiting");
                    }
                });
            }
        }
    }

    pub(super) fn import_window(&mut self, ctx: &egui::Context) {
        if !self.intake.visible {
            return;
        }
        let mut visible = true;
        let response = egui::Window::new("Import logs")
            .enabled(!self.closing)
            .id(egui::Id::unique("import_window"))
            .open(&mut visible)
            .collapsible(false)
            .default_width(480.0)
            .resizable(true)
            .show(ctx, |ui| {
                self.import_content(ui);
            });
        if !visible {
            self.dismiss_import();
        }
        if response.is_some()
            && self.pending_sql.is_none()
            && !self.confirm_exit
            && !egui::Popup::is_any_open(ctx)
            && ctx.input_mut(|input| input.consume_key(egui::Modifiers::NONE, egui::Key::Escape))
        {
            self.dismiss_import();
        }
        if !self.intake.visible
            && let Some(id) = self.import_trigger
        {
            ctx.memory_mut(|memory| memory.request_focus(id));
        }
    }

    pub(super) fn import_content(&mut self, ui: &mut egui::Ui) {
        self.import_progress(ui);
        ui.horizontal(|ui| {
            if ui
                .add_enabled(self.mutation.is_none(), egui::Button::new("Add files…"))
                .clicked()
            {
                self.pick_import();
            }
            if ui
                .add_enabled(
                    self.mutation.is_none(),
                    egui::Button::new("Add Hoot folder…"),
                )
                .on_hover_text("Import the bus files in a Hoot run folder as one recording.")
                .clicked()
            {
                self.pick_run();
            }
        });
        egui::ScrollArea::vertical()
            .max_height((ui.ctx().content_rect().height() - 180.0).max(180.0))
            .show(ui, |ui| self.import_rows(ui));
    }

    fn import_rows(&mut self, ui: &mut egui::Ui) {
        if self.intake.request.groups.is_empty() {
            ui.label("Add files or drop logs here to start.");
        }
        let mut changed = false;
        let mut robot_change = None;
        let mut remove = None;
        let editing = self.mutation.is_none() && !self.intake.creating;
        for index in 0..self.intake.request.groups.len() {
            let mut group = self.intake.request.groups[index].clone();
            let reviewed = self
                .intake
                .review
                .as_ref()
                .and_then(|r| r.groups.get(index))
                .cloned();
            let review = reviewed.as_ref();
            ui.push_id(index, |ui| {
                    ui.group(|ui| {
                        let path = group
                            .run_directory
                            .as_ref()
                            .or_else(|| group.inputs.first());
                        if let Some(path) = path {
                            ui.horizontal(|ui| {
                                ui.strong(path.file_name().unwrap_or_default().to_string_lossy());
                                let remove_button = ui.add_enabled(editing, egui::Button::new("🗑").small())
                                    .on_hover_text("Remove from import");
                                remove_button.widget_info(|| egui::WidgetInfo::labeled(
                                    egui::Role::Button, editing, "Remove from import"));
                                if remove_button.clicked() { remove = Some(index); }
                            });
                            egui::CollapsingHeader::new("File details").show(ui, |ui| {
                                ui.label(path.display().to_string());
                            });
                        }
                        if let Some(review) = review {
                            ui.weak(match review.state {
                                ReviewState::Ready => "Ready",
                                ReviewState::Decision => "Choose robot or session",
                                ReviewState::Excluded => "Unavailable",
                            });
                        }
                        if group.run_directory.is_none() {
                            self.file_progress(ui, index, 0);
                        }
                        if group.run_directory.is_some() {
                            ui.weak("Run folder · one recording");
                        }
                        if let Some(review) = review {
                            for reason in &review.reasons {
                                ui.label(reason);
                            }
                            for (file_index, file) in review.files.iter().enumerate() {
                                if let Some(evidence) = &file.evidence {
                                    egui::CollapsingHeader::new("Log metadata")
                                        .id_salt(&file.path)
                                        .show(ui, |ui| {
                                            ui.weak("Header timestamps are provenance only; clocks are not aligned.");
                                            ui.add(egui::Label::new(serde_json::to_string_pretty(evidence).unwrap_or_default()).wrap().selectable(true));
                                        });
                                }
                                if group.run_directory.is_some() {
                                    ui.label(file.path.file_name().unwrap_or_default().to_string_lossy())
                                        .on_hover_text(file.path.display().to_string());
                                    self.file_progress(ui, index, file_index);
                                }
                                if file.duplicate {
                                    ui.weak(
                                        "Already imported for this robot.",
                                    );
                                }
                                for owner in &file.owners {
                                    ui.label(format!(
                                        "Also used by: {}",
                                        self.catalog.robot_label(owner)
                                    ));
                                }
                            }
                        }
                        ui.add_enabled_ui(editing, |ui| {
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
                                            self.intake.creating = true;
                                            self.intake.creating_group = Some(index);
                                            self.intake.focus_name = true;
                                            self.intake.create_error = None;
                                            ui.close();
                                        }
                                    });
                            });
                            ui.label("Session");
                            let mut mode = match group.destination {
                                Some(ImportDestination::CreateSession { .. }) => 1,
                                Some(ImportDestination::AttachSession { .. }) => 2,
                                None => 0,
                            };
                            let old_mode = mode;
                            egui::ComboBox::from_id_salt("destination")
                                .selected_text(match mode {
                                    1 => "New session",
                                    2 => "Existing session",
                                    _ => "Use log metadata",
                                })
                                .show_ui(ui, |ui| {
                                    ui.selectable_value(
                                        &mut mode,
                                        0,
                                        "Use log metadata",
                                    );
                                    ui.selectable_value(&mut mode, 1, "New session");
                                    ui.selectable_value(&mut mode, 2, "Existing session");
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
                                    ui.label("Session name");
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
            self.intake.request.groups[index] = group;
            if self.intake.creating && self.intake.creating_group == Some(index) {
                ui.push_id(("create_robot", index), |ui| self.robot_form(ui));
            }
        }
        if let Some(index) = remove {
            self.remove_import(index);
            changed = true;
        }
        if let Some((index, robot)) = robot_change {
            self.change_group_robot(index, robot);
            changed = true;
        }
        if changed {
            self.schedule_review();
        }
        if self.intake.creating && self.intake.creating_group.is_none() {
            self.robot_form(ui);
        }
        if self.intake.review_job.is_some() {
            ui.horizontal(|ui| {
                ui.spinner();
                ui.label("Checking files…");
                if ui.button("Cancel check").clicked() {
                    self.retire_review();
                    self.intake.review_due = None;
                    self.intake.review_error = Some(Error::new(
                        "cancelled",
                        "Check cancelled. Recheck files to continue.",
                    ));
                }
            });
        }
        if let Some(error) = &self.intake.review_error {
            error_message(ui, "Could not check files", error);
        }
        if let Some(error) = &self.intake.import_error {
            error_message(ui, "Import failed", error);
        }
        self.import_outcomes(ui);
        ui.separator();
        if self.intake.running {
            return;
        }
        if self.intake.creating {
            return;
        }
        let uncertain = self.has_uncertain_import();
        if uncertain {
            ui.label("Import outcome uncertain. Check the catalog for imported logs before starting again.");
            if ui.button("Start after checking").clicked() {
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
                        egui::Button::new("Import"),
                    )
                    .clicked()
            {
                self.start_batch_import();
            }
            let needs_recheck = self.intake.review_error.is_some()
                || self.intake.review.as_ref().is_some_and(|review| {
                    review.groups.iter().any(|group| {
                        group.state == ReviewState::Excluded && !group.request.excluded
                    })
                });
            if needs_recheck && ui.button("Recheck files").clicked() {
                self.refresh_review();
            }
            if ui.button("Close").clicked() {
                self.dismiss_import();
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
        self.intake.progress =
            std::sync::Arc::new(std::sync::Mutex::new(vec![
                None;
                self.intake.executing_paths.len()
            ]));
        let progress = self.intake.progress.clone();
        self.mutation = Some(Job::start(1800, move |control| {
            Ok(Mutation::Imported(
                library.execute_reviewed_batch_with_progress(&request, &control, |index, phase| {
                    if let Ok(mut progress) = progress.lock() {
                        if let Some(slot) = progress.get_mut(index) {
                            *slot = Some(phase);
                        }
                    }
                    Ok(())
                }),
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
            self.dismiss_import();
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
                    name.scroll_to_me_animation(
                        Some(egui::Align::Center),
                        egui::style::ScrollAnimation::none(),
                    );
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

fn phase_label(phase: ImportPhase) -> &'static str {
    match phase {
        ImportPhase::Checking => "Checking files",
        ImportPhase::Reading | ImportPhase::Copying { .. } => "Reading log",
        ImportPhase::Decoding { .. } => "Reading log records",
        ImportPhase::Buffering { .. } => "Reading values",
        ImportPhase::Prepared => "Checking destination",
        ImportPhase::CreatingFields { .. } => "Preparing fields",
        ImportPhase::Writing | ImportPhase::WritingRows { .. } => "Writing telemetry",
        ImportPhase::Flushing => "Saving records",
        ImportPhase::Aligning => "Aligning logs",
        ImportPhase::UpdatingColumns { .. } => "Updating views",
        ImportPhase::BeforeCommit => "Committing",
        ImportPhase::Completed => "Imported or already present",
        ImportPhase::Failed => "Failed",
        ImportPhase::NotAttempted => "Not attempted",
    }
}

fn show_phase(ui: &mut egui::Ui, phase: ImportPhase) {
    let counts = match phase {
        ImportPhase::Copying { bytes, total } => Some((bytes, total, "bytes")),
        // The label already names the unit.
        ImportPhase::UpdatingColumns { completed, total } => Some((completed, total, "")),
        ImportPhase::CreatingFields { completed, total } => Some((completed, total, "fields")),
        ImportPhase::WritingRows { completed, total } => Some((completed, total, "records")),
        ImportPhase::Buffering {
            observations,
            total,
        } => Some((observations, total, "records")),
        _ => None,
    };
    if let Some((completed, total, unit)) = counts.filter(|(_, total, _)| *total > 0) {
        ui.add(
            egui::ProgressBar::new((completed as f64 / total as f64) as f32).text(
                format!("{} · {completed}/{total} {unit}", phase_label(phase))
                    .trim_end()
                    .to_owned(),
            ),
        );
    } else {
        if !matches!(
            phase,
            ImportPhase::Completed | ImportPhase::Failed | ImportPhase::NotAttempted
        ) {
            ui.spinner();
        }
        if let ImportPhase::Decoding { observations } = phase {
            ui.label(format!("Reading log · {observations} records checked"));
        } else {
            ui.label(phase_label(phase));
        }
    }
}
