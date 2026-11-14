//! Opt-in native renderer acceptance harness; never enabled in normal builds.
use super::*;
use std::sync::{Arc, Mutex};

struct NativeBenchmark {
    desktop: Desktop,
    started: Instant,
    requested: bool,
    rendered: Arc<Mutex<Option<(f64, usize)>>>,
    samples: Arc<Mutex<Vec<f64>>>,
    failure: Arc<Mutex<Option<String>>>,
}

impl eframe::App for NativeBenchmark {
    fn logic(&mut self, ctx: &egui::Context, _: &mut eframe::Frame) {
        ctx.send_viewport_cmd(egui::ViewportCommand::RequestPaintWhileHidden);
        ctx.request_repaint_after(Duration::from_millis(50));
    }
    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        ui.ctx()
            .send_viewport_cmd(egui::ViewportCommand::RequestPaintWhileHidden);
        self.desktop.main_ui(ui);
        if let Some(error) = &self.desktop.catalog_error {
            *self.failure.lock().unwrap() = Some(error.to_string());
            ui.ctx().send_viewport_cmd(egui::ViewportCommand::Close);
            return;
        }
        let rendered = self.rendered.lock().unwrap().take();
        if let Some((seconds, pixels)) = rendered {
            if pixels == 0 {
                *self.failure.lock().unwrap() = Some("Renderer returned no pixels".into());
            }
            let count = {
                let mut samples = self.samples.lock().unwrap();
                samples.push(seconds);
                samples.len()
            };
            if count == 6 {
                ui.ctx().send_viewport_cmd(egui::ViewportCommand::Close);
            } else {
                self.started = Instant::now();
                self.requested = false;
                self.desktop.reload();
            }
        } else if !self.requested && self.desktop.loaded && self.desktop.catalog_job.is_none() {
            self.requested = true;
            let rendered = self.rendered.clone();
            let started = self.started;
            let context = ui.ctx().clone();
            let first = self.samples.lock().unwrap().is_empty();
            ui.ctx().request_screenshot(move |image| {
                let seconds=started.elapsed().as_secs_f64();
                if first {
                    use std::io::Write;
                    println!("{}",serde_json::json!({"phase":"first_catalog","seconds":seconds,"pixels":image.pixels.len()}));
                    let _=std::io::stdout().flush();
                }
                *rendered.lock().unwrap() = Some((seconds, image.pixels.len()));
                context.request_repaint();
            });
        }
        if self.started.elapsed() > Duration::from_secs(30) {
            *self.failure.lock().unwrap() = Some("Native catalog paint timed out".into());
            ui.ctx().send_viewport_cmd(egui::ViewportCommand::Close);
        }
        ui.ctx().request_repaint_after(Duration::from_millis(50));
    }
}

#[derive(Clone, Copy, Debug)]
pub enum CancelPhase {
    Decode,
    Write,
}

impl CancelPhase {
    fn matches(self, phase: Option<ImportPhase>) -> bool {
        matches!(
            (self, phase),
            (
                Self::Decode,
                Some(ImportPhase::Decoding { observations: 1.. })
            ) | (
                Self::Write,
                Some(
                    ImportPhase::Writing
                        | ImportPhase::CreatingFields { .. }
                        | ImportPhase::WritingRows { .. }
                        | ImportPhase::Buffering { .. }
                        | ImportPhase::Flushing
                )
            )
        )
    }
}

struct CancelBenchmark {
    desktop: Desktop,
    input: PathBuf,
    robot: String,
    phase: CancelPhase,
    started: Instant,
    importing: bool,
    pressed: Option<egui::Pos2>,
    clicked: Option<Instant>,
    requested: bool,
    stopped: Option<f64>,
    rendered: Arc<Mutex<Option<(f64, usize)>>>,
    outcome: Arc<Mutex<Option<(f64, f64, String)>>>,
    failure: Arc<Mutex<Option<String>>>,
}

impl CancelBenchmark {
    fn fail(&self, ctx: &egui::Context, message: impl ToString) {
        *self.failure.lock().unwrap() = Some(message.to_string());
        ctx.send_viewport_cmd(egui::ViewportCommand::Close);
    }
}

impl eframe::App for CancelBenchmark {
    fn logic(&mut self, ctx: &egui::Context, _: &mut eframe::Frame) {
        ctx.send_viewport_cmd(egui::ViewportCommand::RequestPaintWhileHidden);
        ctx.request_repaint_after(Duration::from_millis(50));
    }

    fn raw_input_hook(&mut self, ctx: &egui::Context, raw: &mut egui::RawInput) {
        if self.clicked.is_some() {
            return;
        }
        let active = self
            .desktop
            .intake
            .progress
            .lock()
            .unwrap()
            .first()
            .copied()
            .flatten();
        let ready = self.phase.matches(active);
        // Recheck at release too: a press during decoding must not be counted
        // as a decode cancellation if the worker has already started writing.
        if !ready {
            return;
        }
        let pos = if let Some(pos) = self.pressed {
            Some(pos)
        } else if ready {
            ctx.data(|data| {
                data.get_temp::<egui::Rect>(egui::Id::unique("benchmark_cancel_import"))
            })
            .map(|rect| rect.center())
        } else {
            None
        };
        if let Some(pos) = pos {
            let pressed = self.pressed.is_none();
            raw.events.push(egui::Event::PointerMoved(pos));
            raw.events.push(egui::Event::PointerButton {
                pos,
                button: egui::PointerButton::Primary,
                pressed,
                modifiers: egui::Modifiers::NONE,
            });
            if pressed {
                self.pressed = Some(pos);
            } else {
                self.clicked = Some(Instant::now());
            }
        }
    }

    fn ui(&mut self, ui: &mut egui::Ui, _: &mut eframe::Frame) {
        // Once measured, close the harness directly. The desktop's normal close
        // handler cancels its post-import catalog refresh; that shutdown result
        // is not a cancellation benchmark failure.
        if self.outcome.lock().unwrap().is_some() || self.failure.lock().unwrap().is_some() {
            ui.ctx().send_viewport_cmd(egui::ViewportCommand::Close);
            return;
        }
        ui.ctx().data_mut(|data| {
            data.insert_temp(egui::Id::unique("benchmark_cancel_feedback"), false)
        });
        self.desktop.main_ui(ui);
        if let Some(error) = &self.desktop.catalog_error {
            self.fail(ui.ctx(), error);
            return;
        }
        if !self.importing && self.desktop.loaded {
            self.importing = true;
            self.desktop.intake.visible = true;
            self.desktop.intake.running = true;
            self.desktop.intake.executing_paths = vec![self.input.clone()];
            self.desktop.intake.progress = Arc::new(Mutex::new(vec![None]));
            let progress = self.desktop.intake.progress.clone();
            let library = self.desktop.library.clone();
            let robot = self.robot.clone();
            let input = self.input.clone();
            self.desktop.mutation = Some(Job::start(120, move |control| {
                Ok(Mutation::Imported(library.import_batch_with_progress(
                    &[input],
                    &robot,
                    Default::default(),
                    &control,
                    |_, phase| {
                        progress.lock().unwrap()[0] = Some(phase);
                        Ok(())
                    },
                )))
            }));
        }
        if let Some(clicked) = self.clicked {
            let clicked_phase = ui
                .ctx()
                .data(|data| {
                    data.get_temp::<Option<ImportPhase>>(egui::Id::unique("benchmark_cancel_phase"))
                })
                .flatten();
            if !self.phase.matches(clicked_phase) {
                self.fail(
                    ui.ctx(),
                    format!("Cancellation occurred in an unexpected phase: {clicked_phase:?}"),
                );
                return;
            }
            let cancelled = self.desktop.intake.history.last().is_some_and(|batch|
                !batch.complete && batch.files.iter().any(|file|
                    matches!(&file.outcome, ImportFileOutcome::Failed { error } if error.code == "cancelled")));
            if self.desktop.mutation.is_none() && self.stopped.is_none() {
                if !cancelled {
                    self.fail(
                        ui.ctx(),
                        "Import completed without the expected cancellation",
                    );
                    return;
                }
                self.stopped = Some(clicked.elapsed().as_secs_f64());
            }
            let feedback_drawn = ui
                .ctx()
                .data(|data| data.get_temp::<bool>(egui::Id::unique("benchmark_cancel_feedback")))
                .unwrap_or(false);
            if !self.requested && feedback_drawn {
                self.requested = true;
                let rendered = self.rendered.clone();
                let ctx = ui.ctx().clone();
                ui.ctx().request_screenshot(move |image| {
                    *rendered.lock().unwrap() =
                        Some((clicked.elapsed().as_secs_f64(), image.pixels.len()));
                    ctx.request_repaint();
                });
            }
            if let (Some(stopped), Some((painted, pixels))) =
                (self.stopped, *self.rendered.lock().unwrap())
            {
                if pixels == 0 {
                    self.fail(ui.ctx(), "Cancellation renderer returned no pixels");
                } else {
                    *self.outcome.lock().unwrap() =
                        Some((painted, stopped, format!("{clicked_phase:?}")));
                }
                ui.ctx().send_viewport_cmd(egui::ViewportCommand::Close);
            }
        } else if self.importing && self.desktop.mutation.is_none() {
            self.fail(
                ui.ctx(),
                "Requested import phase was not observed before completion",
            );
        }
        if self.started.elapsed() > Duration::from_secs(30) {
            self.fail(ui.ctx(), "Native cancellation measurement timed out");
        }
        ui.ctx()
            .send_viewport_cmd(egui::ViewportCommand::RequestPaintWhileHidden);
        ui.ctx().request_repaint_after(Duration::from_millis(50));
    }
}

/// Clicks the actual Cancel import button during a real import in a new disposable library.
pub fn cancel(root: PathBuf, input: PathBuf, phase: CancelPhase) -> Result<()> {
    std::fs::create_dir(&root)?;
    let library = Library::open(&root)?;
    let robot = library.create_robot("Cancellation benchmark", 2026, None, &Control::default())?;
    let outcome = Arc::new(Mutex::new(None));
    let failure = Arc::new(Mutex::new(None));
    let measured = outcome.clone();
    let errors = failure.clone();
    let app_library = library.clone();
    eframe::run_native(
        "Hawk Scope cancellation benchmark",
        eframe::NativeOptions {
            viewport: egui::ViewportBuilder::default()
                .with_visible(false)
                .with_inner_size([1160.0, 800.0]),
            ..Default::default()
        },
        Box::new(move |_| {
            Ok(Box::new(CancelBenchmark {
                desktop: Desktop::new(app_library),
                input,
                robot,
                phase,
                started: Instant::now(),
                importing: false,
                pressed: None,
                clicked: None,
                requested: false,
                stopped: None,
                rendered: Default::default(),
                outcome,
                failure,
            }))
        }),
    )
    .map_err(|e| Error::new("benchmark", e))?;
    if let Some(error) = errors.lock().unwrap().take() {
        return Err(Error::new("benchmark", error));
    }
    let (painted, stopped, clicked_phase) = measured
        .lock()
        .unwrap()
        .take()
        .ok_or_else(|| Error::new("benchmark", "Cancellation measurements incomplete"))?;
    let control = Control::new(Duration::from_secs(1));
    let writer = library.writer(&control)?;
    drop(writer);
    let rows = library.query(
        "SELECT count(*) FROM catalog.sources",
        Limits::default(),
        &Control::default(),
    )?;
    if rows.rows != vec![vec![serde_json::json!("0")]] {
        return Err(Error::new("benchmark", "Cancelled source was published"));
    }
    println!(
        "{}",
        serde_json::json!({"metric":"native_import_cancel","phase":format!("{phase:?}"),
        "paint_seconds":painted,"worker_stop_seconds":stopped,"observed_phase_at_click":clicked_phase,
        "measurement":"actual Cancel import pointer release to native screenshot and completed worker join; locks reacquired; no sources published"})
    );
    if painted > 0.250 || stopped > 1.0 {
        return Err(Error::new(
            "benchmark_threshold",
            "Cancellation exceeded 250ms paint or 1s worker stop",
        ));
    }
    Ok(())
}

/// One fresh native launch and five warm reloads, timed through pixel readback.
pub fn run(library: Library, started: Instant) -> Result<()> {
    let samples = Arc::new(Mutex::new(Vec::<f64>::new()));
    let failure = Arc::new(Mutex::new(None::<String>));
    let result = samples.clone();
    let error = failure.clone();
    eframe::run_native(
        "Hawk Scope lifecycle benchmark",
        eframe::NativeOptions {
            viewport: egui::ViewportBuilder::default()
                .with_visible(false)
                .with_inner_size([1160.0, 800.0]),
            ..Default::default()
        },
        Box::new(move |_| {
            Ok(Box::new(NativeBenchmark {
                desktop: Desktop::new(library),
                started,
                requested: false,
                rendered: Default::default(),
                samples,
                failure,
            }))
        }),
    )
    .map_err(|e| Error::new("benchmark", e))?;
    if let Some(error) = error.lock().unwrap().take() {
        return Err(Error::new("benchmark", error));
    }
    let samples = result.lock().unwrap();
    if samples.len() != 6 {
        return Err(Error::new(
            "benchmark",
            "Native paint measurements incomplete",
        ));
    }
    println!(
        "{}",
        serde_json::json!({"metric":"native_catalog_paint","fresh_seconds":samples[0],"reload_seconds":&samples[1..],"measurement":"native hidden viewport screenshot readback, process main to first catalog pixels"})
    );
    if samples[0] > 2.0 || samples[1..].iter().any(|s| *s > 1.0) {
        return Err(Error::new(
            "benchmark_threshold",
            "Catalog paint exceeded 2s fresh or 1s warm",
        ));
    }
    Ok(())
}
