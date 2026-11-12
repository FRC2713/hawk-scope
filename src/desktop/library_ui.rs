use super::*;
use std::{path::Path, process::Command};

impl Desktop {
    pub(super) fn measure_storage(&mut self) {
        if self.storage_job.is_some() {
            return;
        }
        self.storage_result = None;
        let library = self.library.clone();
        self.storage_job = Some(Job::start(120, move |control| {
            library.managed_storage(&control)
        }));
    }
    pub(super) fn library_window(&mut self, ctx: &egui::Context) {
        let mut visible = self.library_details;
        egui::Window::new("Library details").open(&mut visible).show(ctx, |ui| {
            copy_value(ui, "Library path", &self.library.root.display().to_string());
            ui.label(format!("{} robots · {} sessions · {} source logs", self.catalog.robots.len(),self.catalog.sessions.len(),self.catalog.sources.len()));
            if let Some(result) = &self.storage_result {
                match result {
                    Ok(storage) => {
                        ui.label(format!("{} total managed storage ({} bytes)", model::bytes_label(storage.total_bytes), storage.total_bytes));
                        ui.weak(format!("Current file lengths; {} links excluded", storage.skipped_links));
                    }
                    Err(error) => error_message(ui, "Could not measure managed storage", error),
                }
            }
            if let Some(job) = &self.storage_job {
                ui.label("Measuring managed storage…");
                if ui.button("Cancel measurement").clicked() { job.cancel(); }
            } else if ui.button("Measure storage").clicked() { self.measure_storage(); }
            let label = if matches!(self.folder_result, Some(Err(_))) { "Retry opening folder" } else { "Open library folder" };
            if ui.add_enabled(self.folder_job.is_none(), egui::Button::new(label)).clicked() {
                self.folder_result = None;
                let path = self.library.root.clone();
                let opener = self.folder_opener;
                self.folder_job = Some(Job::start(30, move |control| opener(&path, &control)));
            }
            if let Some(Err(error)) = &self.folder_result {
                error_message(ui, "Could not open the system file browser", error);
                ui.label("Your data remains at the library path above. Copy the path or retry opening it.");
            }
            copy_value(ui, "Catalog snapshot", &self.catalog.snapshot);
        });
        self.library_details = visible;
    }
}

pub(super) fn open_folder(path: &Path, control: &Control) -> Result<()> {
    control.check()?;
    #[cfg(windows)]
    let mut command = {
        use std::os::windows::process::CommandExt;
        let mut command = Command::new("powershell.exe");
        // Pass the path as data through the environment, never as shell source.
        command.args(["-NoProfile", "-NonInteractive", "-Command", "try { Start-Process -FilePath $env:HAWK_SCOPE_FOLDER -ErrorAction Stop } catch { [Console]::Error.WriteLine($_.Exception.Message); exit 1 }"])
            .env("HAWK_SCOPE_FOLDER", path).creation_flags(0x08000000);
        command
    };
    #[cfg(not(windows))]
    let mut command = {
        let mut command = Command::new(if cfg!(target_os = "macos") {
            "open"
        } else {
            "xdg-open"
        });
        command.arg(path);
        command
    };
    let mut child = command
        .stdout(std::process::Stdio::null())
        .stderr(std::process::Stdio::null())
        .spawn()
        .map_err(|e| Error::new("folder_open", e))?;
    loop {
        if let Err(error) = control.check() {
            let _ = child.kill();
            let _ = child.wait();
            return Err(error);
        }
        if let Some(status) = child.try_wait().map_err(|e| Error::new("folder_open", e))? {
            return if status.success() {
                Ok(())
            } else {
                Err(Error::new(
                    "folder_open",
                    format!(
                        "The system folder opener exited with {status}. Copy the library path or retry."
                    ),
                ))
            };
        }
        std::thread::sleep(Duration::from_millis(20));
    }
}
