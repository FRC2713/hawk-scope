use super::*;

impl Desktop {
    pub(super) fn startup_view(&mut self, ui: &mut egui::Ui) {
        egui::CentralPanel::default().show(ui, |ui| {
            if let Some(error) = &self.catalog_error {
                let incompatible = matches!(
                    error.code.as_str(),
                    "unsupported_schema" | "unsupported_layout" | "reset_failed"
                );
                if error.code == "cancelled" {
                    ui.heading("Opening cancelled");
                } else {
                    error_message(ui, "Could not open library", error);
                }
                if ui
                    .add_enabled(!self.closing, egui::Button::new("Retry"))
                    .clicked()
                {
                    self.reload();
                }
                if incompatible
                    && ui
                        .add_enabled(!self.closing, egui::Button::new("Delete library…"))
                        .clicked()
                {
                    self.confirm_delete_library = true;
                }
            } else if let Some(job) = &self.catalog_job {
                ui.heading(if self.deleting_library {
                    "Deleting library…"
                } else if job.cancelling() {
                    "Cancelling…"
                } else {
                    "Opening library"
                });
                ui.spinner();
                if ui
                    .add_enabled(
                        !self.deleting_library && !job.cancelling(),
                        egui::Button::new("Cancel"),
                    )
                    .clicked()
                {
                    job.cancel();
                }
            }
        });
        if self.confirm_delete_library {
            let response = egui::Modal::new(egui::Id::unique("delete_library")).show(ui.ctx(), |ui| {
                ui.heading("Delete library?");
                ui.label("This deletes all sessions, imported data and query history in this library. This cannot be undone.");
                ui.label(self.library.root.display().to_string());
                ui.label("Close external clients using this library before deleting it.");
                ui.label("Original logs outside this folder will not be deleted.");
                ui.horizontal(|ui| {
                    if ui.button("Cancel").clicked() { self.confirm_delete_library = false; }
                    if ui.add_enabled(!self.closing, egui::Button::new("Delete library")).clicked() {
                        self.confirm_delete_library = false;
                        self.deleting_library = true;
                        self.query.source_history_id = None;
                        self.pending_history_id = None;
                        self.pending_sql = None;
                        self.history = Default::default();
                        self.knowledge.reset();
                        self.catalog_error = None;
                        let library = self.library.clone();
                        self.catalog_job = Some(Job::start(120, move |control| {
                            library.reset_library(&control)?;
                            Ok(Catalog::default())
                        }));
                    }
                });
            });
            if response.should_close() {
                self.confirm_delete_library = false;
            }
        }
    }

    pub(super) fn reconcile_selection(&mut self) {
        let sessions = self.catalog.matching_sessions(&self.search);
        if self.selected_session.is_some()
            && !sessions
                .iter()
                .any(|session| Some(&session.id) == self.selected_session.as_ref())
        {
            self.selection_message = Some(
                if self
                    .selected_session
                    .as_ref()
                    .is_some_and(|id| self.catalog.session(id).is_some())
                {
                    "Selected session is outside this search. Select another session."
                } else {
                    "Selected session is no longer available. Select another session."
                }
                .into(),
            );
            self.selected_session = None;
            self.selected_field = None;
        }
        if self
            .pending_tree_reveal
            .as_ref()
            .is_some_and(|id| !sessions.iter().any(|session| &session.id == id))
        {
            self.pending_tree_reveal = None;
        }
    }

    pub(super) fn catalog_view(&mut self, ui: &mut egui::Ui) {
        egui::Panel::left("sessions")
            .resizable(true)
            .default_size(360.0)
            .size_range(240.0..=600.0)
            .show(ui, |ui| self.session_list(ui));
        egui::CentralPanel::default().show(ui, |ui| {
            if let Some(error) = &self.catalog_error {
                error_message(ui, "Could not load catalog", error);
                if self.loaded {
                    ui.weak("Showing the last loaded catalog.");
                }
                ui.separator();
            }
            if !self.loaded {
                if self.catalog_job.is_some() {
                    ui.spinner();
                    ui.label("Loading catalog…");
                }
                return;
            }
            let Some(session) = self
                .selected_session
                .as_ref()
                .and_then(|id| self.catalog.session(id))
                .cloned()
            else {
                ui.label(if let Some(message) = &self.selection_message {
                    message.as_str()
                } else if self.catalog.sessions.is_empty() {
                    "No sessions yet."
                } else {
                    "Select a session."
                });
                return;
            };
            egui::ScrollArea::vertical()
                .id_salt(("session_details", &session.id))
                .show(ui, |ui| {
                    ui.horizontal_wrapped(|ui| {
                        ui.strong(session.title());
                        for (label, analytical) in
                            [("Raw samples", false), ("Analytical samples", true)]
                        {
                            let response = ui.add_enabled(
                                self.query.job.is_none() && self.catalog.names.is_some(),
                                egui::Button::new(label),
                            );
                            if response.clicked()
                                && let Some(sql) =
                                    model::session_sql(&self.catalog, &session, analytical)
                            {
                                self.dialog_return_focus = Some(response.id);
                                self.use_sql(sql);
                            }
                        }
                    });
                    ui.label(format!(
                        "{} · {}",
                        self.catalog.robot_label(&session.robot),
                        session.group()
                    ));
                    if session.kind == "practice" {
                        self.practice_editor(ui, &session);
                    }
                    for source in self.catalog.sources_for(&session.id) {
                        if let Some((_, status)) = source
                            .provenance
                            .iter()
                            .find(|(label, _)| label == "Alignment")
                        {
                            ui.weak(format!("{}: {status}", source.filename()));
                        }
                    }
                    self.session_details(ui, &session);
                    ui.separator();
                    self.fields(ui, &session);
                });
        });
    }

    fn session_list(&mut self, ui: &mut egui::Ui) {
        ui.horizontal(|ui| {
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                if ui
                    .add_enabled(self.catalog_job.is_none(), egui::Button::new("Refresh"))
                    .clicked()
                {
                    self.reload();
                }
                ui.add(
                    egui::TextEdit::singleline(&mut self.search)
                        .id(egui::Id::unique("catalog_search"))
                        .hint_text("Find session, tag, event or robot")
                        .desired_width(ui.available_width()),
                );
            });
        });
        let search_changed = self.tree_search != self.search;
        if search_changed {
            self.reconcile_selection();
        }
        if self.catalog_job.is_some() {
            ui.horizontal(|ui| {
                ui.spinner();
                ui.weak("Loading…");
            });
        }
        if !self.loaded {
            return;
        }
        self.tree_search.clone_from(&self.search);
        let sessions: Vec<_> = self
            .catalog
            .matching_sessions(&self.search)
            .into_iter()
            .cloned()
            .collect();
        let search = self.search.trim().to_lowercase();
        let robots: Vec<_> = self
            .catalog
            .robots
            .iter()
            .filter(|robot| {
                search.is_empty()
                    || self
                        .catalog
                        .robot_label(&robot.id)
                        .to_lowercase()
                        .contains(&search)
                    || sessions.iter().any(|session| session.robot == robot.id)
            })
            .map(|robot| (robot.id.clone(), self.catalog.robot_label(&robot.id)))
            .collect();
        if robots.is_empty() && !search.is_empty() {
            ui.label("No matching sessions or robots.");
            if ui.button("Clear search").clicked() {
                self.search.clear();
                self.reconcile_selection();
            }
        } else if self.catalog.sessions.is_empty() && search.is_empty() {
            ui.label("Import a log to add a session.");
        }
        let reveal = self.pending_tree_reveal.clone();
        let reveal_robot = reveal
            .as_ref()
            .and_then(|id| self.catalog.session(id))
            .map(|session| session.robot.clone());
        egui::ScrollArea::vertical()
            .id_salt("session_tree")
            .auto_shrink([false, false])
            .show(ui, |ui| {
                for (robot_id, label) in robots {
                    // CollapsingHeader otherwise extends beyond a narrow pane, even
                    // when the surrounding UI requests truncation.
                    let text = egui::WidgetText::from(label.as_str()).into_galley(
                        ui,
                        Some(egui::TextWrapMode::Truncate),
                        (ui.available_width()
                            - ui.spacing().indent
                            - ui.spacing().button_padding.x)
                            .max(0.0),
                        egui::TextStyle::Button,
                    );
                    let should_reveal = reveal_robot.as_ref() == Some(&robot_id);
                    let mut revealed = false;
                    let branch = egui::CollapsingHeader::new(text)
                        .id_salt(("catalog_robot", &robot_id))
                        .open(
                            (should_reveal || search_changed && !search.is_empty()).then_some(true),
                        )
                        .show(ui, |ui| {
                            let robot_sessions: Vec<_> = sessions
                                .iter()
                                .filter(|session| session.robot == robot_id)
                                .collect();
                            let empty = robot_sessions.is_empty();
                            let mut groups = std::collections::BTreeMap::new();
                            for session in robot_sessions {
                                groups
                                    .entry((session.kind == "match", session.group().to_owned()))
                                    .or_insert_with(Vec::new)
                                    .push(session);
                            }
                            for ((is_match, group), sessions) in groups {
                                let reveal_group = sessions
                                    .iter()
                                    .any(|session| reveal.as_ref() == Some(&session.id));
                                let label = if group.is_empty() {
                                    "Unknown event"
                                } else {
                                    &group
                                };
                                let text = egui::WidgetText::from(label).into_galley(
                                    ui,
                                    Some(egui::TextWrapMode::Truncate),
                                    (ui.available_width()
                                        - ui.spacing().indent
                                        - ui.spacing().button_padding.x)
                                        .max(0.0),
                                    egui::TextStyle::Button,
                                );
                                let mut group_revealed = false;
                                let group_branch = egui::CollapsingHeader::new(text)
                                    .id_salt(("catalog_group", &robot_id, is_match, &group))
                                    .default_open(true)
                                    .open(
                                        (reveal_group || search_changed && !search.is_empty())
                                            .then_some(true),
                                    )
                                    .show(ui, |ui| {
                                        for session in sessions {
                                            let selected =
                                                self.selected_session.as_ref() == Some(&session.id);
                                            let mut text = RichText::new(session.title());
                                            if selected {
                                                text = text
                                                    .background_color(
                                                        ui.visuals().selection.bg_fill,
                                                    )
                                                    .color(ui.visuals().selection.stroke.color);
                                            }
                                            let response = ui
                                                .push_id(&session.id, |ui| {
                                                    ui.add(
                                                        egui::Label::new(text)
                                                            .truncate()
                                                            .selectable(false)
                                                            .sense(egui::Sense::click()),
                                                    )
                                                })
                                                .inner
                                                .on_hover_text(format!(
                                                    "{}\n{}",
                                                    session.name,
                                                    session.group()
                                                ));
                                            if response.clicked() {
                                                response.request_focus();
                                                self.select_session(session.id.clone());
                                            }
                                            if reveal.as_ref() == Some(&session.id) {
                                                response.scroll_to_me(Some(egui::Align::Center));
                                                group_revealed = true;
                                            }
                                        }
                                    });
                                revealed |= group_revealed && group_branch.fully_open();
                                group_branch.header_response.on_hover_text(label);
                            }
                            if empty {
                                ui.weak("No sessions yet.");
                            }
                        });
                    if revealed && branch.fully_open() {
                        self.pending_tree_reveal = None;
                    }
                    branch.header_response.on_hover_text(label);
                }
            });
    }

    fn practice_editor(&mut self, ui: &mut egui::Ui, session: &model::Session) {
        let busy = self.practice_job.is_some() || self.practice_saved.is_some();
        let draft = self
            .practice_drafts
            .entry(session.id.clone())
            .or_insert_with(|| PracticeDraft {
                dirty: false,
                name: session.name.clone(),
                tags: session.tags.join(", "),
                error: None,
            });
        ui.add_enabled_ui(!busy, |ui| {
            ui.label("Practice name");
            draft.dirty |= ui
                .add(
                    egui::TextEdit::singleline(&mut draft.name)
                        .id(egui::Id::unique(("practice_name", &session.id))),
                )
                .changed();
            ui.label("Tags (comma separated)");
            draft.dirty |= ui
                .add(
                    egui::TextEdit::singleline(&mut draft.tags)
                        .id(egui::Id::unique(("practice_tags", &session.id))),
                )
                .changed();
        });
        if let Some(error) = &draft.error {
            error_message(ui, "Could not save practice", error);
        }
        let save = ui
            .add_enabled(!busy, egui::Button::new("Save practice"))
            .clicked();
        if busy {
            ui.weak("Saving…");
        }
        if save {
            draft.error = None;
            let name = draft.name.clone();
            let tags = if draft.tags.trim().is_empty() {
                Vec::new()
            } else {
                draft.tags.split(',').map(str::to_owned).collect()
            };
            let library = self.library.clone();
            let id = session.id.clone();
            let robot = session.robot.clone();
            self.practice_saving = Some(id.clone());
            self.practice_job = Some(Job::start(120, move |control| {
                library.update_practice(&robot, &id, &name, &tags, &control)?;
                Ok(id)
            }));
        }
    }

    fn session_details(&self, ui: &mut egui::Ui, session: &model::Session) {
        egui::CollapsingHeader::new("Session and source details")
            .id_salt(&session.id)
            .show(ui, |ui| {
                let robot = self.catalog.robot(&session.robot);
                if let Some(robot) = robot {
                    if !robot.team.is_empty() {
                        ui.label(format!("Team {}", robot.team));
                    }
                    copy_value(ui, "Robot ID", &robot.id);
                }
                copy_value(ui, "Session ID", &session.id);
                ui.label(if session.kind == "match" {
                    "Competition match"
                } else {
                    "Practice"
                });

                for source in self.catalog.sources_for(&session.id) {
                    if let Some((_, status)) = source
                        .provenance
                        .iter()
                        .find(|(label, _)| label == "Alignment")
                    {
                        ui.label(format!("{}: {status}", source.filename()));
                    }
                    egui::CollapsingHeader::new(format!(
                        "{} · {} · {} observations",
                        source.filename(),
                        model::bytes_label(source.bytes),
                        source.observations
                    ))
                    .id_salt(&source.id)
                    .show(ui, |ui| {
                        copy_value(ui, "Original path", &source.original);
                        copy_value(
                            ui,
                            "Saved original",
                            &self
                                .library
                                .root
                                .join(&source.retained)
                                .display()
                                .to_string(),
                        );
                        copy_value(ui, "Source ID", &source.id);
                        copy_value(ui, "Recording ID", &source.recording);
                        copy_value(ui, "SHA-256", &source.hash);
                        copy_value(ui, "Decoder", &source.decoder);
                        for (label, value) in &source.provenance {
                            copy_value(ui, label, value);
                        }
                    });
                }
            });
    }

    pub(super) fn fields(&mut self, ui: &mut egui::Ui, session: &model::Session) {
        ui.horizontal_wrapped(|ui| {
            ui.strong("Fields");
            let old_scope = self.all_robot_fields;
            egui::ComboBox::from_id_salt("field_scope")
                .selected_text(if self.all_robot_fields {
                    "All sessions for this robot"
                } else {
                    "This session"
                })
                .show_ui(ui, |ui| {
                    ui.selectable_value(&mut self.all_robot_fields, false, "This session");
                    ui.selectable_value(
                        &mut self.all_robot_fields,
                        true,
                        "All sessions for this robot",
                    );
                });
            if old_scope != self.all_robot_fields {
                self.selected_field = None;
            }
        });
        ui.horizontal(|ui| {
            ui.label("Find field");
            ui.add(
                egui::TextEdit::singleline(&mut self.field_search)
                    .hint_text("Name or type")
                    .desired_width(f32::INFINITY),
            );
        });
        let fields: Vec<_> = self
            .catalog
            .matching_fields(&session.id, self.all_robot_fields, &self.field_search)
            .into_iter()
            .cloned()
            .collect();
        if self
            .selected_field
            .as_ref()
            .is_some_and(|key| !fields.iter().any(|field| &field.key() == key))
        {
            self.selected_field = None;
        }
        let mut by_column = std::collections::HashMap::new();
        let mut groups: Vec<Vec<&model::Field>> = Vec::new();
        for field in &fields {
            let index = *by_column.entry(field.column.as_str()).or_insert_with(|| {
                groups.push(Vec::new());
                groups.len() - 1
            });
            groups[index].push(field);
        }
        ui.weak(format!("{} fields", groups.len()));
        if fields.is_empty() {
            ui.label(if self.field_search.trim().is_empty() {
                "No recorded fields."
            } else {
                "No matching fields."
            });
            return;
        }
        // Use the remaining inspector space, reserving room only for selected-field details.
        let detail_height = if self.selected_field.is_some() {
            150.0
        } else {
            0.0
        };
        let field_height =
            (ui.clip_rect().bottom() - ui.cursor().top() - detail_height - 30.0).max(120.0);
        let multiple_sources = fields.iter().any(|field| field.source != fields[0].source);
        let mut table = TableBuilder::new(ui)
            .id_salt(("field_table", &session.id, self.all_robot_fields))
            .striped(true)
            .sense(egui::Sense::click())
            .resizable(true)
            .max_scroll_height(field_height)
            .column(Column::remainder().at_least(100.0))
            .column(Column::initial(90.0).at_least(70.0));
        if multiple_sources {
            table = table.column(Column::initial(170.0).at_least(80.0));
        }
        table
            .header(22.0, |mut header| {
                for name in if multiple_sources {
                    &["Name", "Type", "Source"][..]
                } else {
                    &["Name", "Type"][..]
                } {
                    header.col(|ui| {
                        ui.strong(*name);
                    });
                }
            })
            .body(|body| {
                body.rows(24.0, groups.len(), |mut row| {
                    let group = &groups[row.index()];
                    let field = group[0];
                    let selected = group
                        .iter()
                        .any(|f| self.selected_field.as_ref() == Some(&f.key()));
                    row.set_selected(selected);
                    row.col(|ui| {
                        table_value(ui, RichText::new(&field.name).monospace())
                            .on_hover_text(&field.name);
                    });
                    row.col(|ui| {
                        table_value(ui, &field.declared);
                    });
                    if multiple_sources {
                        row.col(|ui| {
                            let source_count = group
                                .iter()
                                .map(|f| &f.source)
                                .collect::<std::collections::HashSet<_>>()
                                .len();
                            if source_count > 1 {
                                table_value(ui, format!("{source_count} sources"));
                                return;
                            }
                            let source = self
                                .catalog
                                .sources
                                .iter()
                                .find(|source| source.id == field.source);
                            let name = source
                                .map(|source| source.filename())
                                .unwrap_or("Unavailable");
                            let response = table_value(ui, name);
                            response.on_hover_text(format!("{} · {}", name, field.source));
                        });
                    }
                    if row.response().clicked() {
                        row.response().request_focus();
                        self.selected_field = Some(field.key());
                    }
                });
            });
        if let Some(field) = fields
            .iter()
            .find(|field| self.selected_field.as_ref() == Some(&field.key()))
        {
            ui.separator();
            let group = &groups[by_column[field.column.as_str()]];
            if group.len() > 1 {
                let label = |f: &model::Field| {
                    let source = self.catalog.sources.iter().find(|s| s.id == f.source);
                    let filename = source.map_or("Unavailable", |s| s.filename());
                    let session = source
                        .and_then(|s| self.catalog.session(&s.session))
                        .map(|s| s.title())
                        .unwrap_or_default();
                    format!(
                        "{filename} · {session} · entry {} · declaration {}",
                        f.entry, f.lifecycle
                    )
                };
                egui::ComboBox::from_id_salt(("field_recording", &field.column))
                    .selected_text(label(field))
                    .show_ui(ui, |ui| {
                        for declaration in group {
                            ui.selectable_value(
                                &mut self.selected_field,
                                Some(declaration.key()),
                                label(declaration),
                            );
                        }
                    });
            }
            self.signal_actions(ui, field);
            ui.add(
                egui::Label::new(RichText::new(&field.name).monospace().strong())
                    .wrap()
                    .selectable(true),
            );
            ui.horizontal_wrapped(|ui| {
                ui.label(&field.declared);
                let sql = model::field_sql(&self.catalog, field);
                let response = ui.add_enabled(
                    self.query.job.is_none() && sql.is_some(),
                    egui::Button::new("Raw samples"),
                );
                if response.clicked() {
                    self.dialog_return_focus = Some(response.id);
                    self.use_sql(sql.unwrap());
                }
            });
            if let Some(source) = self
                .catalog
                .sources
                .iter()
                .find(|source| source.id == field.source)
            {
                let source_session = self
                    .catalog
                    .session(&source.session)
                    .map(|session| format!("{} · {}", session.title(), session.group()))
                    .unwrap_or_default();
                ui.add(
                    egui::Label::new(format!("{} · {}", source.filename(), source_session)).wrap(),
                );
            }
            egui::CollapsingHeader::new("Technical details")
                .id_salt(field.key())
                .show(ui, |ui| {
                    if let Some(binding) = self.catalog.names.as_ref().and_then(|n| {
                        n.fields
                            .iter()
                            .find(|b| field.column.strip_prefix("f_") == Some(b.entity_id.as_str()))
                    }) {
                        copy_value(
                            ui,
                            "Readable relation",
                            binding.relation.as_deref().unwrap_or("Unavailable"),
                        );
                        copy_value(ui, "Readable column", &binding.preferred);
                    }
                    if let Some(names) = &self.catalog.names {
                        if let Some(source) =
                            names.sources.iter().find(|s| s.entity_id == field.source)
                        {
                            copy_value(ui, "Source key", &source.key);
                            if let Some(session) = names
                                .sessions
                                .iter()
                                .find(|s| Some(&s.entity_id) == source.session_id.as_ref())
                            {
                                copy_value(ui, "Session key", &session.key);
                            }
                        }
                    }
                    copy_value(ui, "Raw relation", &field.raw_relation);
                    copy_value(ui, "Analytical relation", &field.analytical_relation);
                    copy_value(ui, "SQL column", &field.column);
                    copy_value(ui, "SQL type", &field.logical_type);
                    copy_value(ui, "Origin sequence (BIGINT)", &field.origin_sequence);
                    copy_value(ui, "Origin time (BIGINT)", &field.origin_time);
                    copy_value(ui, "Origin field (VARCHAR)", &field.origin_field);
                    copy_value(ui, "Origin source (VARCHAR)", &field.origin_source);
                    copy_value(
                        ui,
                        "Origin session time (BIGINT)",
                        &field.origin_session_time,
                    );
                    copy_value(ui, "Source ID", &field.source);
                    egui::CollapsingHeader::new("Event columns").show(ui, |ui| {
                        for (name, kind) in crate::core::query::ANALYTICAL_COLUMNS {
                            copy_value(ui, kind, name);
                        }
                    });
                    if !field.metadata.is_empty() {
                        copy_value(ui, "Recorded metadata", &field.metadata);
                    }
                });
        }
    }
}
