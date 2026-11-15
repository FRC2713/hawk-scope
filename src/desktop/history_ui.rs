use super::*;
use crate::core::history::{Page, Record, Search};

pub(super) struct History {
    pub filter: Search,
    pub page: Option<Page>,
    pub selected: Option<String>,
    pub detail: Option<Record>,
    pub error: Option<Error>,
    pub detail_error: Option<Error>,
    search_job: Option<Job<Page>>,
    detail_job: Option<Job<Record>>,
    retry_job: Option<Job<Record>>,
    recover_job: Option<Job<usize>>,
    message: Option<String>,
    retry_operation: Option<String>,
    pub saved_retry: Option<String>,
}
impl Default for History {
    fn default() -> Self {
        Self {
            filter: Search {
                limit: 20,
                ..Default::default()
            },
            page: None,
            selected: None,
            detail: None,
            error: None,
            detail_error: None,
            search_job: None,
            detail_job: None,
            retry_job: None,
            recover_job: None,
            message: None,
            retry_operation: None,
            saved_retry: None,
        }
    }
}
impl History {
    pub fn cancel(&self) {
        if let Some(job) = &self.search_job {
            job.cancel();
        }
        if let Some(job) = &self.detail_job {
            job.cancel();
        }
        if let Some(job) = &self.retry_job {
            job.cancel();
        }
        if let Some(job) = &self.recover_job {
            job.cancel();
        }
    }
    pub fn busy(&self) -> bool {
        self.search_job.is_some()
            || self.detail_job.is_some()
            || self.retry_job.is_some()
            || self.recover_job.is_some()
    }
    pub fn search(&mut self, library: &Library) {
        if self.search_job.is_some() {
            return;
        }
        let library = library.clone();
        let search = self.filter.clone();
        self.error = None;
        self.search_job = Some(Job::start(120, move |c| {
            library.history_search(&search, &c)
        }));
    }
    pub fn inspect(&mut self, library: &Library, id: String) {
        if self.detail_job.is_some() {
            return;
        }
        self.selected = Some(id.clone());
        self.detail = None;
        self.detail_error = None;
        let library = library.clone();
        self.detail_job = Some(Job::start(120, move |c| library.history_get(&id, &c)));
    }
    pub fn retry(&mut self, library: &Library, id: String) {
        if self.retry_job.is_some() {
            return;
        }
        let library = library.clone();
        self.message = None;
        self.retry_operation = Some(id.clone());
        self.retry_job = Some(Job::start(30, move |c| library.history_retry(&id, &c)));
    }
    pub fn poll(&mut self) {
        if let Some(result) = self.search_job.as_mut().and_then(Job::poll) {
            self.search_job = None;
            match result {
                Ok(page) => self.page = Some(page),
                Err(e) => self.error = Some(e),
            }
        }
        if let Some(result) = self.detail_job.as_mut().and_then(Job::poll) {
            self.detail_job = None;
            match result {
                Ok(record) => self.detail = Some(record),
                Err(e) => self.detail_error = Some(e),
            }
        }
        if let Some(result) = self.retry_job.as_mut().and_then(Job::poll) {
            self.retry_job = None;
            match result {
                Ok(record) => {
                    self.saved_retry = self.retry_operation.take();
                    self.message =
                        Some("History saved. Choose Run in SQL to execute a query.".into());
                    self.detail = Some(record);
                }
                Err(e) => self.detail_error = Some(e),
            }
        }
        if let Some(result) = self.recover_job.as_mut().and_then(Job::poll) {
            self.recover_job = None;
            match result {
                Ok(count) => {
                    self.message = Some(format!(
                        "Recovered {count} interrupted queries. Refresh to view history."
                    ))
                }
                Err(e) => self.error = Some(e),
            }
        }
    }
}
fn optional_filter(ui: &mut egui::Ui, label: &str, value: &mut Option<String>) {
    let mut text = value.clone().unwrap_or_default();
    ui.label(label);
    ui.text_edit_singleline(&mut text);
    *value = if text.is_empty() { None } else { Some(text) };
}
impl Desktop {
    pub(super) fn history_window(&mut self, ctx: &egui::Context) {
        if !self.query.history_visible {
            return;
        }
        if self.history.page.is_none() && self.history.error.is_none() && !self.history.busy() {
            self.history.search(&self.library);
        }
        let mut visible = true;
        let mut open = None;
        egui::Window::new("History").open(&mut visible).default_size([700.0,550.0]).show(ctx,|ui| {
            let history=&mut self.history;
            ui.horizontal(|ui| {
                ui.label("Search");ui.text_edit_singleline(&mut history.filter.text);
                if ui.add_enabled(history.search_job.is_none(),egui::Button::new("Search history")).clicked(){history.filter.before=None;history.search(&self.library);}
            });
            ui.horizontal(|ui| {
                ui.label("Outcome");
                egui::ComboBox::from_id_salt("history_outcome").selected_text(history.filter.outcome.as_deref().unwrap_or("All")).show_ui(ui,|ui| {
                    ui.selectable_value(&mut history.filter.outcome,None,"All");
                    for outcome in ["success","failure","cancelled","timeout","interrupted","not_run","running"] {ui.selectable_value(&mut history.filter.outcome,Some(outcome.into()),outcome);}
                });
                if ui.button("Refresh").clicked(){history.search(&self.library);}
                if ui.add_enabled(!history.busy(),egui::Button::new("Recover interrupted queries")).clicked(){let library=self.library.clone();history.recover_job=Some(Job::start(120,move |c|library.history_recover(&c)));}
            });
            egui::CollapsingHeader::new("Requested context filters").show(ui,|ui| {
                ui.label("These identify the requested context. They do not prove which data contributed to the result.");
                egui::Grid::new("history_filters").num_columns(2).show(ui,|ui| {
                    optional_filter(ui,"Robot ID",&mut history.filter.robot_id);ui.end_row();
                    optional_filter(ui,"Session ID",&mut history.filter.session_id);ui.end_row();
                    optional_filter(ui,"Source ID",&mut history.filter.source_id);ui.end_row();
                });
            });
            if history.busy(){ui.horizontal(|ui|{ui.spinner();ui.label("Loading history…");});}
            if let Some(error)=&history.error {error_message(ui,"Could not load history",error);if ui.button("Retry search").clicked(){history.search(&self.library);}}
            if let Some(message)=&history.message {ui.label(message);}
            let mut inspect=None;
            if let Some(page)=&history.page {
                if page.records.is_empty(){ui.label(if page.has_history {"No matches"}else{"No history"});}
                egui::ScrollArea::vertical().id_salt("history_results").max_height(180.0).show(ui,|ui| {
                    for record in &page.records {
                        let title=record.name.as_deref().unwrap_or(&record.sql);
                        let title:String=title.chars().take(100).collect();
                        if ui.selectable_label(history.selected.as_ref()==Some(&record.id),format!("{} · {} · {}",record.origin,record.outcome,title)).clicked(){inspect=Some(record.id.clone());}
                    }
                });
                if page.more && ui.button("Older matches").clicked(){history.filter.before=page.next.clone();history.search(&self.library);}
            }
            if let Some(id)=inspect {history.inspect(&self.library,id);}
            if let Some(error)=&history.detail_error {
                error_message(ui,if error.code=="missing_entity" {"History entry missing"}else{"Could not read history entry"},error);
                if ui.button("Retry inspection").clicked(){if let Some(id)=history.selected.clone(){history.inspect(&self.library,id);}}
            }
            if let Some(record)=&history.detail {
                ui.separator();
                if ui.add_enabled(self.query.job.is_none(),egui::Button::new("Open in SQL")).clicked(){open=Some((record.sql.clone(),record.id.clone()));}
                ui.label(format!("{} · {}",record.origin,record.outcome));
                ui.label("Contributing context unavailable");
                egui::ScrollArea::both().id_salt("history_details").max_height(240.0).show(ui,|ui| {
                    ui.add(egui::TextEdit::multiline(&mut record.sql.as_str()).code_editor().desired_width(f32::INFINITY));
                    egui::CollapsingHeader::new("Details").show(ui,|ui| {ui.monospace(serde_json::to_string_pretty(record).unwrap_or_default());});
                });
            }
        });
        self.query.history_visible = visible;
        if let Some((sql, id)) = open {
            self.use_history_sql(sql, Some(id));
        }
    }
}
