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
        let ready = path.is_file()
            && path
                .extension()
                .is_some_and(|e| e.eq_ignore_ascii_case("wpilog"));
        if !ready && !succeeded {
            ui.colored_label(
                ui.visuals().error_fg_color,
                if !path.is_file() {
                    "File unavailable. Choose another file."
                } else {
                    "Choose a .wpilog file."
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
                        ready && self.mutation.is_none(),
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
        self.mutation = Some(Job::start(1800, move |control| {
            library
                .import_with_options(
                    &path,
                    &robot,
                    crate::core::import::ImportOptions {
                        allow_additional_robot,
                    },
                    &control,
                )
                .map(Mutation::Imported)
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
}
