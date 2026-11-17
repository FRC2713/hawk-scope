use super::*;

impl Desktop {
    pub(super) fn query_view(&mut self, ui: &mut egui::Ui) {
        let library = self.library.clone();
        self.query.requested_context = Default::default();
        if let Some(session) = self
            .catalog
            .sessions
            .iter()
            .find(|s| Some(&s.id) == self.selected_session.as_ref())
        {
            self.query.requested_context.session_id = Some(session.id.clone());
            self.query.requested_context.robot_id = Some(session.robot.clone());
        }
        let allow_shortcut = !self.closing
            && !self.confirm_exit
            && self.pending_sql.is_none()
            && ui.ctx().memory(|memory| {
                memory.has_focus(egui::Id::unique("sql_text")) && memory.top_modal_layer().is_none()
            });
        egui::Panel::top("sql_editor").resizable(true).default_size(240.0).size_range(110.0..=650.0)
            .show(ui, |ui| {
                query_toolbar(ui, &mut self.query, &library, allow_shortcut);
                egui::CollapsingHeader::new("Query reference").show(ui, |ui| {
                    ui.monospace("catalog.robots · catalog.sessions · catalog.recordings · catalog.sources · catalog.fields");
                    ui.label("SELECT / WITH queries. Default result limits: 10,000 rows / 16 MiB.");
                    ui.label("Use Catalog to inspect fields and generate editable SQL.");
                });
                if let Some(message) = &self.query.export_message {
                    match message {
                        Ok(message) => { ui.weak(message); }
                        Err(error) => { error_message(ui, "SQL export failed", error); }
                    }
                }
                egui::ScrollArea::both().id_salt("sql_text_scroll").auto_shrink([false, false]).show(ui, |ui| {
                    let response = ui.add(egui::TextEdit::multiline(&mut self.query.sql).code_editor()
                        .id(egui::Id::unique("sql_text")).desired_width(f32::INFINITY).desired_rows(5));
                    if self.query.focus_editor { response.request_focus(); self.query.focus_editor = false; }
                });
            });
        if let Some((row, column)) = self.query.selected_cell {
            let cell = self.query.result.as_ref().and_then(|result| {
                Some((
                    result.columns.get(column)?,
                    result.rows.get(row)?.get(column)?,
                ))
            });
            if let Some((column_info, value)) = cell {
                let column_info = column_info.clone();
                let value = value.clone();
                let run_id = self.query.result.as_ref().unwrap().run_id.clone();
                egui::Panel::bottom("cell_details")
                    .resizable(true)
                    .default_size(150.0)
                    .size_range(90.0..=500.0)
                    .show(ui, |ui| {
                        ui.horizontal_wrapped(|ui| {
                            ui.strong(format!("Row {} · {}", row + 1, column_info.name));
                            ui.label(format!(
                                "{} · {}",
                                column_info.logical_type, column_info.encoding
                            ));
                            if ui.button("Copy exact value").clicked() {
                                ui.ctx().copy_text(exact_value(&value));
                            }
                            if ui.small_button("Close").clicked() {
                                self.query.selected_cell = None;
                            }
                        });
                        let value_text = display_value(&value, &column_info);
                        egui::ScrollArea::both()
                            .id_salt(("full_cell", &run_id, row, column))
                            .auto_shrink([false, false])
                            .show(ui, |ui| {
                                ui.add(
                                    egui::TextEdit::multiline(&mut value_text.as_str())
                                        .code_editor()
                                        .desired_width(f32::INFINITY),
                                );
                            });
                    });
            }
        }
        egui::CentralPanel::default().show(ui, |ui| {
            if let Some(status) = &self.query.history_save {
                if !status.saved {
                    ui.label("History was not saved. Your query outcome is shown below.");
                    if let Some(error) = &status.error {
                        error_message(ui, "History save failed", error);
                    }
                    if ui.button("Retry history save").clicked() {
                        self.history
                            .retry(&self.library, status.operation_id.clone());
                        self.query.history_visible = true;
                    }
                }
            }
            if let Some(error) = &self.query.error {
                let title = match error.code.as_str() {
                    "cancelled" => "Query cancelled",
                    "timeout" => "Query timed out",
                    _ => "Query failed",
                };
                error_message(ui, title, error);
                ui.separator();
            }
            let Some(result) = &self.query.result else {
                if self.query.job.is_none() && self.query.error.is_none() {
                    ui.weak("Not run");
                }
                return;
            };
            result_status(ui, &self.query, result);
            if result.rows.is_empty() {
                ui.label("0 rows");
            }
            if !result.columns.is_empty() {
                result_table(
                    ui,
                    result,
                    &mut self.query.selected_cell,
                    std::mem::take(&mut self.query.reset_result_scroll),
                );
            }
        });
    }
}

fn query_toolbar(ui: &mut egui::Ui, query: &mut Query, library: &Library, allow_shortcut: bool) {
    ui.horizontal(|ui| {
        if let Some(job) = &query.job {
            ui.spinner();
            ui.label(if job.cancelling() {
                "Cancelling…".into()
            } else {
                format!("Running · {:.1}s", job.started.elapsed().as_secs_f32())
            });
            if ui
                .add_enabled(!job.cancelling(), egui::Button::new("Cancel"))
                .clicked()
            {
                job.cancel();
            }
        } else {
            let shortcut = allow_shortcut
                && ui.input_mut(|input| input.consume_key(egui::Modifiers::CTRL, egui::Key::Enter));
            if ui
                .add_enabled(!query.sql.trim().is_empty(), egui::Button::new("Run"))
                .on_hover_text("Ctrl+Enter")
                .clicked()
                || (shortcut && !query.sql.trim().is_empty())
            {
                let library = library.clone();
                let sql = query.sql.clone();
                query.executed_sql = sql.clone();
                query.error = None;
                query.history_save = None;
                let mut request =
                    crate::core::history::Submission::new(sql, "desktop", Limits::default());
                request.source_history_id = query.source_history_id.clone();
                request.requested_context = query.requested_context.clone();
                query.job = Some(Job::start(120, move |control| {
                    library.submit_query(request, &control)
                }));
            }
        }
        if ui.button("Copy SQL").clicked() {
            ui.ctx().copy_text(query.sql.clone());
        }
        if ui.button("History").clicked() {
            query.history_visible = true;
        }
        if query.dirty() {
            ui.weak("Edited");
        }
        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
            ui.menu_button("More", |ui| {
                if ui.button("Export SQL…").clicked() {
                    ui.close();
                    if let Some(path) = rfd::FileDialog::new()
                        .add_filter("SQL", &["sql"])
                        .set_file_name("query.sql")
                        .save_file()
                    {
                        match std::fs::write(&path, &query.sql) {
                            Ok(()) => {
                                query.safe_sql = query.sql.clone();
                                query.export_message = Some(Ok(format!(
                                    "Exported {}",
                                    path.file_name().unwrap_or_default().to_string_lossy()
                                )));
                            }
                            Err(error) => {
                                query.export_message = Some(Err(Error::new("export_failed", error)))
                            }
                        }
                    }
                }
            });
        });
    });
}

fn result_status(ui: &mut egui::Ui, query: &Query, data: &QueryResult) {
    ui.horizontal_wrapped(|ui| {
        ui.strong(if query.job.is_some() || query.error.is_some() {
            "Previous result"
        } else {
            "Results"
        });
        let duration = query
            .elapsed
            .map(|duration| format!(" · {:.2}s", duration.as_secs_f64()))
            .unwrap_or_default();
        ui.label(format!(
            "{} rows · {} columns{}",
            data.rows.len(),
            data.columns.len(),
            duration
        ));
    });
    if !data.complete {
        ui.colored_label(
            ui.visuals().warn_fg_color,
            format!(
                "Partial results: {}",
                data.limit_reason
                    .as_ref()
                    .map(limit_description)
                    .unwrap_or_else(|| "result limit reached".into())
            ),
        );
    }
    if query.stale {
        ui.label("Catalog changed. Run again to use current data.");
    }
    if query.sql != query.result_sql {
        ui.weak("SQL changed since this result.");
    }
    egui::CollapsingHeader::new("Result details").show(ui, |ui| {
        ui.label(&query.result_time);
        copy_value(ui, "Snapshot", &data.snapshot_id);
        copy_value(ui, "Run ID", &data.run_id);
        copy_value(ui, "Executed SQL", &query.result_sql);
    });
}

fn limit_description(reason: &serde_json::Value) -> String {
    match (
        reason.get("kind").and_then(serde_json::Value::as_str),
        reason.get("limit").and_then(serde_json::Value::as_u64),
    ) {
        (Some("rows"), Some(limit)) => format!("result limit of {limit} rows reached"),
        (Some("bytes"), Some(limit)) => format!("result limit of {limit} bytes reached"),
        _ => reason.to_string(),
    }
}

fn result_table(
    ui: &mut egui::Ui,
    data: &QueryResult,
    selected: &mut Option<(usize, usize)>,
    reset_scroll: bool,
) {
    let mut scroll = egui::ScrollArea::horizontal()
        .id_salt("result_horizontal")
        .auto_shrink([false, false]);
    if reset_scroll {
        scroll = scroll.horizontal_scroll_offset(0.0);
    }
    scroll.show(ui, |ui| {
        let mut table = TableBuilder::new(ui)
            .id_salt("results")
            .striped(true)
            .sense(egui::Sense::click())
            .resizable(true)
            .min_scrolled_height(40.0);
        if reset_scroll {
            table = table.vertical_scroll_offset(0.0);
        }
        for column in &data.columns {
            let width = (column.name.chars().count() as f32 * 7.0 + 30.0).clamp(140.0, 300.0);
            table = table.column(Column::initial(width).at_least(80.0).clip(true));
        }
        table
            .header(36.0, |mut header| {
                for column in &data.columns {
                    header.col(|ui| {
                        ui.add(egui::Label::new(RichText::new(&column.name).strong()).truncate())
                            .on_hover_text(&column.name);
                        ui.add(
                            egui::Label::new(RichText::new(&column.logical_type).small())
                                .truncate(),
                        )
                        .on_hover_text(format!("{} · {}", column.logical_type, column.encoding));
                    });
                }
            })
            .body(|body| {
                body.rows(24.0, data.rows.len(), |mut row| {
                    let row_index = row.index();
                    for (column_index, (value, column)) in
                        data.rows[row_index].iter().zip(&data.columns).enumerate()
                    {
                        row.set_selected(*selected == Some((row_index, column_index)));
                        let (_, response) = row.col(|ui| {
                            let text = preview_value(value, column);
                            table_value(ui, RichText::new(text).monospace());
                        });
                        if response.clicked() {
                            response.request_focus();
                            *selected = Some((row_index, column_index));
                        }
                    }
                });
            });
    });
}
fn exact_value(value: &serde_json::Value) -> String {
    if value.is_null() {
        "NULL".into()
    } else {
        model::text(value)
    }
}
fn display_value(value: &serde_json::Value, column: &crate::core::query::Column) -> String {
    if value.is_null() {
        return "NULL".into();
    }
    match value {
        serde_json::Value::String(text) if column.encoding == "base64" => format!("base64: {text}"),
        serde_json::Value::String(_)
            if column.logical_type == "VARCHAR" || column.logical_type == "JSON" =>
        {
            value.to_string()
        }
        _ => model::text(value),
    }
}
fn preview_value(value: &serde_json::Value, column: &crate::core::query::Column) -> String {
    let value = display_value(value, column);
    let mut chars = value.chars();
    let mut preview: String = chars.by_ref().take(200).collect();
    if chars.next().is_some() {
        preview.push('…');
    }
    preview.replace('\n', "↵").replace('\r', "")
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;
    fn column(kind: &str, encoding: &'static str) -> crate::core::query::Column {
        crate::core::query::Column {
            name: "value".into(),
            logical_type: kind.into(),
            encoding,
        }
    }
    #[test]
    fn values_stay_distinct_and_exact() {
        let text = column("VARCHAR", "json");
        assert_eq!(display_value(&json!(null), &text), "NULL");
        assert_eq!(display_value(&json!("NULL"), &text), "\"NULL\"");
        assert_eq!(display_value(&json!(""), &text), "\"\"");
        assert_eq!(
            display_value(&json!([]), &column("BIGINT[]", "decimal-string")),
            "[]"
        );
        let integer = json!("18446744073709551615");
        assert_eq!(
            display_value(&integer, &column("UBIGINT", "decimal-string")),
            "18446744073709551615"
        );
        assert_eq!(exact_value(&integer), "18446744073709551615");
        assert_eq!(
            display_value(&json!("AAEC"), &column("BLOB", "base64")),
            "base64: AAEC"
        );
        assert_eq!(exact_value(&json!("AAEC")), "AAEC");
        let long = json!("x".repeat(300));
        assert!(preview_value(&long, &text).ends_with('\u{2026}'));
        assert_eq!(exact_value(&long).len(), 300);
    }
}
