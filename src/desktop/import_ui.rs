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

    fn import_content(&mut self, ui: &mut egui::Ui) {
        let Some(path) = self.intake.path.clone() else {
            return;
        };
        ui.add(
            egui::Label::new(
                RichText::new(path.file_name().unwrap_or_default().to_string_lossy()).strong(),
            )
            .wrap(),
        );
        if let Ok(metadata) = path.metadata() {
            ui.weak(format!("WPILog · {}", model::bytes_label(metadata.len())));
        }
        egui::CollapsingHeader::new("File details").show(ui, |ui| {
            copy_value(ui, "Original path", &path.display().to_string());
            if let Some(evidence) = &self.intake.evidence {
                if let Some(header) = evidence.get("header_evidence").filter(|h| !h.is_null()) {
                    ui.label(format!(
                        "Bus: {} | Header start: {} Unix seconds (provenance only)",
                        header["source"].as_str().unwrap_or_default(),
                        header["start_time_unix_seconds"]
                    ));
                }
            }
        });
        let succeeded = self.intake.outcome.as_ref().is_some_and(Result::is_ok);
        if succeeded {
            self.import_outcome(ui);
        } else {
            ui.add_enabled_ui(self.mutation.is_none() && !self.intake.creating, |ui| {
                ui.horizontal(|ui| {
                    ui.label("Robot");
                    egui::ComboBox::from_id_salt("import_robot")
                        .selected_text(if self.intake.robot.is_empty() {
                            "Choose a robot".into()
                        } else {
                            self.catalog.robot_label(&self.intake.robot)
                        })
                        .width(330.0)
                        .show_ui(ui, |ui| {
                            for robot in &self.catalog.robots {
                                ui.selectable_value(
                                    &mut self.intake.robot,
                                    robot.id.clone(),
                                    self.catalog.robot_label(&robot.id),
                                );
                            }
                            ui.separator();
                            if ui.button("Create robot…").clicked() {
                                self.intake.creating = true;
                                self.intake.focus_name = true;
                                self.intake.create_error = None;
                                ui.close();
                            }
                        });
                });
            });
            ui.add_enabled_ui(self.mutation.is_none(), |ui| {
                ui.label("Session destination");
                egui::ComboBox::from_id_salt("import_destination")
                    .selected_text(match self.intake.destination_mode { 1 => "Create session", 2 => "Attach to session", _ => "Choose destination (required for Hoot)" })
                    .show_ui(ui, |ui| {
                        ui.selectable_value(&mut self.intake.destination_mode, 0, "WPILog automatic / unresolved Hoot");
                        ui.selectable_value(&mut self.intake.destination_mode, 1, "Create session");
                        ui.selectable_value(&mut self.intake.destination_mode, 2, "Attach to session");
                    });
                if self.intake.destination_mode == 1 { ui.text_edit_singleline(&mut self.intake.session_name); }
                if self.intake.destination_mode == 2 {
                    egui::ComboBox::from_id_salt("import_session")
                        .selected_text(self.catalog.session(&self.intake.session_id).map(|s| s.title()).unwrap_or_else(|| "Choose session".into()))
                        .show_ui(ui, |ui| {
                            for session in self.catalog.sessions.iter().filter(|s| s.robot == self.intake.robot) {
                                ui.selectable_value(&mut self.intake.session_id, session.id.clone(), session.title());
                            }
                        });
                }
                if path.is_dir() { ui.label("Declared run: Hoot bus files share one recording. Attaching another run creates a separate recording."); }
                else if crate::core::import::is_hoot(&path) { ui.weak("Suggested session name comes from the filename. Confirm create or attach; clocks are not aligned."); }
            });
            if self.intake.creating {
                self.robot_form(ui);
            } else if !self.intake.running {
                self.import_outcome(ui);
            }
        }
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
        let ready = path.is_dir()
            || (path.is_file()
                && path.extension().is_some_and(|e| {
                    e.eq_ignore_ascii_case("wpilog") || e.eq_ignore_ascii_case("hoot")
                }));
        let destination_ready = match self.intake.destination_mode {
            1 => !self.intake.session_name.trim().is_empty(),
            2 => self
                .catalog
                .session(&self.intake.session_id)
                .is_some_and(|s| s.robot == self.intake.robot),
            _ => !path.is_dir() && !crate::core::import::is_hoot(&path),
        };
        if !ready && !succeeded {
            ui.colored_label(
                ui.visuals().error_fg_color,
                if !path.is_file() {
                    "File unavailable. Choose another file."
                } else {
                    "Choose a .wpilog or .hoot file, or a Hoot run directory."
                },
            );
        }
        let indeterminate = self.intake.outcome.as_ref().is_some_and(|result| {
            result
                .as_ref()
                .is_err_and(|error| error.code == "indeterminate")
        });
        ui.horizontal(|ui| {
            if !succeeded && !indeterminate {
                let label = if self.intake.outcome.is_some() {
                    "Retry import"
                } else {
                    "Import"
                };
                if ui
                    .add_enabled(
                        ready
                            && destination_ready
                            && self.catalog.robot(&self.intake.robot).is_some()
                            && self.mutation.is_none(),
                        egui::Button::new(label),
                    )
                    .clicked()
                {
                    self.start_import(path.clone(), false);
                }
            }
            if self.additional_robot_choice()
                && ui
                    .add_enabled(
                        ready && destination_ready && self.mutation.is_none(),
                        egui::Button::new("Import under this robot too"),
                    )
                    .clicked()
            {
                self.start_import(path.clone(), true);
            }
            if ui
                .add_enabled(
                    self.mutation.is_none(),
                    egui::Button::new("Choose another file…"),
                )
                .clicked()
            {
                self.pick_import();
            }
            if ui
                .add_enabled(
                    self.mutation.is_none(),
                    egui::Button::new("Choose run directory..."),
                )
                .clicked()
            {
                self.pick_run();
            }
            if ui
                .button(if succeeded || indeterminate {
                    "Done"
                } else {
                    "Cancel"
                })
                .clicked()
            {
                self.intake = Intake::default();
            }
        });
    }

    fn additional_robot_choice(&self) -> bool {
        self.intake.robot == self.intake.attempt_robot
            && self.intake.outcome.as_ref().is_some_and(|outcome| {
                outcome
                    .as_ref()
                    .is_err_and(|error| error.code == "required_choice")
            })
    }

    fn start_import(&mut self, path: PathBuf, allow_additional_robot: bool) {
        let library = self.library.clone();
        let robot = self.intake.robot.clone();
        self.intake.attempt_robot = robot.clone();
        self.intake.running = true;
        self.intake.outcome = None;
        let destination = match self.intake.destination_mode {
            1 => Some(crate::core::import::ImportDestination::CreateSession {
                label: self.intake.session_name.clone(),
            }),
            2 => Some(crate::core::import::ImportDestination::AttachSession {
                session_id: self.intake.session_id.clone(),
            }),
            _ => None,
        };
        self.mutation = Some(Job::start(1800, move |control| {
            let options = crate::core::import::ImportOptions {
                allow_additional_robot,
            };
            if let Some(destination) = destination {
                let run_directory = path.is_dir().then(|| path.clone());
                let inputs = if path.is_dir() {
                    crate::core::import::run_files(&path)?
                } else {
                    vec![path]
                };
                let batch = library.import_selection_with_progress(
                    &inputs,
                    &robot,
                    options,
                    &crate::core::import::ImportSelection {
                        destination,
                        run_directory,
                    },
                    &control,
                    |_, _| Ok(()),
                )?;
                if !batch.complete {
                    return Err(incomplete_batch_error(batch));
                }
                let mut outcomes: Vec<_> = batch
                    .files
                    .into_iter()
                    .filter_map(|f| match f.outcome {
                        crate::core::import::ImportFileOutcome::Completed { data } => Some(data),
                        _ => None,
                    })
                    .collect();
                // Open a newly committed source's session if a run mixed duplicates
                // and new files, and report all newly imported observations.
                outcomes.sort_by_key(|data| data.status == "duplicate_skipped");
                let observations = outcomes
                    .iter()
                    .filter(|data| data.status == "imported")
                    .map(|data| data.observations)
                    .sum();
                let mut outcome = outcomes
                    .into_iter()
                    .next()
                    .ok_or_else(|| Error::new("invalid_arguments", "No files selected"))?;
                if outcome.status == "imported" {
                    outcome.observations = observations;
                }
                Ok(Mutation::Imported(outcome))
            } else {
                library
                    .import_with_options(&path, &robot, options, &control)
                    .map(Mutation::Imported)
            }
        }));
    }

    pub(super) fn imported_session(&self) -> Option<String> {
        let outcome = self.intake.outcome.as_ref()?.as_ref().ok()?;
        let source = self
            .catalog
            .sources
            .iter()
            .find(|source| source.id == outcome.source_id)?;
        let session = self.catalog.session(&source.session)?;
        (session.robot == outcome.robot_id).then(|| session.id.clone())
    }

    fn import_outcome(&mut self, ui: &mut egui::Ui) {
        let mut open_session = None;
        if let Some(outcome) = &self.intake.outcome {
            match outcome {
                Ok(outcome) => {
                    ui.strong(if outcome.status == "duplicate_skipped" {
                        "Already imported — no data added"
                    } else {
                        "Imported"
                    });
                    ui.label(self.catalog.robot_label(&outcome.robot_id));
                    if outcome.status != "duplicate_skipped" {
                        ui.label(format!("{} observations", outcome.observations));
                    }
                    let session = self.imported_session();
                    if ui
                        .add_enabled(session.is_some(), egui::Button::new("Open session"))
                        .clicked()
                    {
                        open_session = session.clone();
                    }
                    if self.catalog_job.is_some() {
                        ui.horizontal(|ui| {
                            ui.spinner();
                            ui.weak("Refreshing catalog…");
                        });
                    } else if session.is_none() {
                        ui.label("The source is committed, but its session could not be loaded.");
                        if ui.button("Retry catalog").clicked() {
                            self.reload();
                        }
                    }
                }
                Err(error) => {
                    if !self.intake.attempt_robot.is_empty() {
                        ui.weak(format!(
                            "Attempted for {}",
                            self.catalog.robot_label(&self.intake.attempt_robot)
                        ));
                    }
                    if let Some(files) = error.details.as_ref().and_then(|d| d["files"].as_array())
                    {
                        egui::CollapsingHeader::new("Per-file results")
                            .default_open(true)
                            .show(ui, |ui| {
                                for file in files {
                                    ui.label(format!(
                                        "{}: {}",
                                        file["path"].as_str().unwrap_or_default(),
                                        file["status"].as_str().unwrap_or_default()
                                    ));
                                    if let Some(message) = file["error"]["message"].as_str() {
                                        ui.label(message);
                                    }
                                }
                            });
                    }
                    let title = import_status(error);
                    if error.code == "required_choice" {
                        ui.strong(title);
                        if let Some(owners) = error
                            .details
                            .as_ref()
                            .and_then(|details| details["owners"].as_array())
                        {
                            for owner in owners {
                                if let Some(robot) = owner["robot_id"].as_str() {
                                    ui.label(format!(
                                        "Already imported under {}",
                                        self.catalog.robot_label(robot)
                                    ));
                                }
                            }
                        }
                        ui.label("Import under this robot too, choose an existing robot, or cancel. Existing assignments are preserved.");
                        egui::CollapsingHeader::new("Conflict details").show(ui, |ui| {
                            ui.add(egui::Label::new(&error.message).wrap().selectable(true));
                        });
                    } else {
                        error_message(ui, title, error);
                        if error.code == "indeterminate" {
                            ui.label("Verify the source in the catalog before another attempt.");
                        }
                    }
                }
            }
        }
        if let Some(id) = open_session {
            self.reveal_session(id);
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
                    self.intake.creating = false;
                    self.intake.create_error = None;
                }
            }
        });
    }
    fn submit_robot(&mut self) {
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
fn incomplete_batch_error(batch: crate::core::import::ImportBatchOutcome) -> Error {
    use crate::core::import::ImportFileOutcome;
    let errors: Vec<_> = batch
        .files
        .iter()
        .filter_map(|file| match &file.outcome {
            ImportFileOutcome::Failed { error } | ImportFileOutcome::NotAttempted { error } => {
                Some(error)
            }
            _ => None,
        })
        .collect();
    // A stopped/uncertain batch must not offer an ownership retry. Otherwise
    // ownership is actionable even when an earlier file failed to decode.
    let priority = |error: &&Error| match error.code.as_str() {
        "indeterminate" => 0,
        "cancelled" | "timeout" | "disk_full" => 1,
        "required_choice" => 2,
        _ => 3,
    };
    let mut error = errors
        .iter()
        .copied()
        .min_by_key(priority)
        .cloned()
        .unwrap_or_else(|| Error::new("batch_incomplete", "No files imported"));
    let mut owners = Vec::new();
    for error in errors.iter().filter(|e| e.code == "required_choice") {
        if let Some(values) = error.details.as_ref().and_then(|d| d["owners"].as_array()) {
            for owner in values {
                if !owners.contains(owner) {
                    owners.push(owner.clone());
                }
            }
        }
    }
    error.details = Some(serde_json::json!({"files": batch.files, "owners": owners}));
    error
}
fn import_status(error: &Error) -> &'static str {
    match error.code.as_str() {
        "required_choice" => "Robot choice required",
        "cancelled" => "Import cancelled",
        "timeout" => "Import timed out",
        "indeterminate" => "Import outcome uncertain",
        _ => "Import failed",
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn desktop_explicit_action_imports_and_next_attempt_requires_choice() {
        let directory = tempfile::tempdir().unwrap();
        let library = Library::open(directory.path()).unwrap();
        let c = Control::default();
        let a = library.create_robot("A", 2026, None, &c).unwrap();
        let b = library.create_robot("B", 2026, None, &c).unwrap();
        let third = library.create_robot("C", 2026, None, &c).unwrap();
        let path = directory.path().join("empty.wpilog");
        std::fs::write(&path, b"WPILOG\x00\x01\x00\x00\x00\x00").unwrap();
        let first = library.import(&path, &a, &c).unwrap();
        let mut app = Desktop::new(library.clone());
        app.catalog_job = None;
        app.set_import(path.clone());
        app.intake.robot = b.clone();
        let finish = |app: &mut Desktop| {
            let deadline = Instant::now() + Duration::from_secs(30);
            loop {
                if let Some(result) = app.mutation.as_mut().and_then(Job::poll) {
                    app.mutation = None;
                    app.intake.running = false;
                    app.intake.outcome = Some(result.map(|mutation| match mutation {
                        Mutation::Imported(outcome) => outcome,
                        _ => panic!("unexpected robot creation"),
                    }));
                    break;
                }
                assert!(Instant::now() < deadline, "Import job did not finish");
                std::thread::sleep(Duration::from_millis(10));
            }
        };
        app.start_import(path.clone(), false);
        finish(&mut app);
        assert!(app.additional_robot_choice());
        app.start_import(path.clone(), true);
        finish(&mut app);
        let source = &app
            .intake
            .outcome
            .as_ref()
            .unwrap()
            .as_ref()
            .unwrap()
            .source_id;
        assert_eq!(&library.import(&path, &b, &c).unwrap().source_id, source);
        assert_eq!(
            library.import(&path, &a, &c).unwrap().source_id,
            first.source_id
        );
        app.set_import(path.clone());
        app.intake.robot = third;
        app.start_import(path, false);
        finish(&mut app);
        assert!(app.additional_robot_choice());
    }
    #[test]
    fn additional_robot_choice_uses_details_and_resets_for_new_intake() {
        let directory = tempfile::tempdir().unwrap();
        let mut app = Desktop::new(Library::open(directory.path()).unwrap());
        app.catalog_job = None;
        app.set_import("one.wpilog".into());
        app.intake.robot = "destination".into();
        app.intake.attempt_robot = "destination".into();
        let mut error = Error::new("required_choice", "Structured ownership");
        error.details =
            Some(serde_json::json!({"owners": [{"robot_id": "owner", "source_id": "source"}]}));
        app.intake.outcome = Some(Err(error));
        assert!(app.additional_robot_choice());
        let text = super::super::tests::rendered_text(|ui| app.import_content(ui));
        assert!(text.contains("Import under this robot too"));
        assert!(text.contains("Already imported under"));
        app.intake.robot = "different".into();
        assert!(!app.additional_robot_choice());
        app.set_import("two.wpilog".into());
        assert!(!app.additional_robot_choice());
        assert!(app.intake.outcome.is_none());
    }
    #[test]
    fn uncertain_outcome_has_no_retry_and_cancellation_is_distinct() {
        let directory = tempfile::tempdir().unwrap();
        let mut app = Desktop::new(Library::open(directory.path()).unwrap());
        app.catalog_job = None;
        app.intake.path = Some("missing.wpilog".into());
        app.intake.outcome = Some(Err(Error::new(
            "indeterminate",
            "Publication could not be established",
        )));
        let text = super::super::tests::rendered_text(|ui| app.import_content(ui));
        assert!(text.contains("Import outcome uncertain"));
        assert!(!text.contains("Retry import"));
        app.intake.outcome = Some(Err(Error::new("cancelled", "Operation cancelled")));
        let text = super::super::tests::rendered_text(|ui| app.import_content(ui));
        assert!(text.contains("Import cancelled"));
        assert!(text.contains("Retry import"));
        assert!(!text.contains("Imported"));
    }
    #[test]
    fn invalid_robot_input_retains_pending_file_and_form() {
        let directory = tempfile::tempdir().unwrap();
        let mut app = Desktop::new(Library::open(directory.path()).unwrap());
        app.catalog_job = None;
        app.set_import("one.wpilog".into());
        app.intake.creating = true;
        app.intake.name = "Practice robot".into();
        app.intake.team = "-1".into();
        app.submit_robot();
        assert!(app.mutation.is_none());
        assert_eq!(app.intake.team, "-1");
        assert_eq!(app.intake.name, "Practice robot");
        assert_eq!(
            app.intake.path.as_deref(),
            Some(std::path::Path::new("one.wpilog"))
        );
        assert!(app.intake.creating);
        assert!(app.intake.create_error.is_some());
    }
    #[test]
    fn hoot_destination_controls_and_header_evidence_render() {
        let directory = tempfile::tempdir().unwrap();
        let path = directory.path().join("rio.hoot");
        std::fs::write(
            &path,
            include_bytes!("../../tests/fixtures/synthetic-two-double.hoot"),
        )
        .unwrap();
        let mut app = Desktop::new(Library::open(directory.path()).unwrap());
        app.catalog_job = None;
        app.set_import(path);
        assert_eq!(app.intake.destination_mode, 0);
        assert!(app.intake.evidence.is_some());
        let text = super::super::tests::rendered_text(|ui| app.import_content(ui));
        assert!(text.contains("Session destination"));
        assert!(text.contains("Choose destination"));
        assert!(text.contains("Choose run directory"));
        app.intake.destination_mode = 1;
        let text = super::super::tests::rendered_text(|ui| app.import_content(ui));
        assert!(text.contains("Create session"));
    }
    #[test]
    fn incomplete_run_keeps_ownership_choice_without_masking_stop_errors() {
        use crate::core::import::{ImportBatchOutcome, ImportFileOutcome, ImportFileResult};
        let batch = |codes: &[&str]| {
            ImportBatchOutcome {
            complete: false,
            files: codes.iter().enumerate().map(|(index, code)| {
                let mut error = Error::new(code, format!("file {index}"));
                if *code == "required_choice" { error.details = Some(serde_json::json!({"owners": [{"robot_id": "owner", "source_id": "source"}]})); }
                ImportFileResult { path: format!("{index}.hoot").into(), outcome: ImportFileOutcome::Failed { error } }
            }).collect(),
        }
        };
        let directory = tempfile::tempdir().unwrap();
        let mut app = Desktop::new(Library::open(directory.path()).unwrap());
        app.catalog_job = None;
        app.set_import("run".into());
        app.intake.robot = "destination".into();
        app.intake.attempt_robot = "destination".into();
        for codes in [["decode", "required_choice"], ["required_choice", "decode"]] {
            let error = incomplete_batch_error(batch(&codes));
            assert_eq!(error.code, "required_choice");
            assert_eq!(
                error.details.as_ref().unwrap()["files"]
                    .as_array()
                    .unwrap()
                    .len(),
                2
            );
            assert_eq!(
                error.details.as_ref().unwrap()["owners"]
                    .as_array()
                    .unwrap()
                    .len(),
                1
            );
            app.intake.outcome = Some(Err(error));
            assert!(app.additional_robot_choice());
            let text = super::super::tests::rendered_text(|ui| app.import_content(ui));
            assert!(text.contains("Import under this robot too"));
            assert!(text.contains("file 0"));
            assert!(text.contains("file 1"));
        }
        for stop in ["indeterminate", "cancelled", "timeout", "disk_full"] {
            let error = incomplete_batch_error(batch(&["decode", "required_choice", stop]));
            assert_eq!(error.code, stop);
            assert_eq!(
                error.details.as_ref().unwrap()["owners"]
                    .as_array()
                    .unwrap()
                    .len(),
                1
            );
            app.intake.outcome = Some(Err(error));
            assert!(!app.additional_robot_choice());
            if stop == "indeterminate" {
                let text = super::super::tests::rendered_text(|ui| app.import_content(ui));
                assert!(!text.contains("Retry import"));
            }
        }
    }
}
