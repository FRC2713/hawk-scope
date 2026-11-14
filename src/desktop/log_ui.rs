use super::*;

impl Desktop {
    pub(super) fn log_view(&mut self, ui: &mut egui::Ui) {
        egui::CentralPanel::default().show(ui, |ui| {
            let log = crate::diagnostics::snapshot();
            ui.heading("Application log");
            if let Some(path) = &log.path {
                copy_value(ui, "Log file", &path.display().to_string());
            }
            if let Some(error) = &log.error {
                ui.colored_label(
                    ui.visuals().error_fg_color,
                    format!("Could not write log: {error}"),
                );
            }
            ui.separator();
            egui::ScrollArea::both()
                .id_salt("application_log")
                .auto_shrink([false, false])
                .stick_to_bottom(true)
                .show_rows(
                    ui,
                    ui.text_style_height(&egui::TextStyle::Monospace),
                    log.entries.len(),
                    |ui, rows| {
                        for index in rows {
                            ui.add(
                                egui::Label::new(RichText::new(&log.entries[index]).monospace())
                                    .extend()
                                    .selectable(true),
                            );
                        }
                    },
                );
        });
    }
}
