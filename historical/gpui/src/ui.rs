use crate::telemetry_plot::{COLORS, TelemetryPlot};
use gpui_kit::base::Disableable;
use gpui_kit::component::chart::LineChart;
use gpui_kit::component::{
    button::{Button, ButtonVariants},
    input::{Input, InputState, Textarea, TextareaState},
};
use gpui_kit::{prelude::*, *};
use hawk_scope::{
    chart,
    data::{self, Cancellation, QueryResult},
};

struct Workbench {
    sql: Entity<TextareaState>,
    offset: Entity<InputState>,
    offset_b: f64,
    viewport: Option<chart::Viewport>,
    demo_grid: bool,
    demo_linear: bool,
    demo_reference: bool,
    selected: String,
    result: Option<QueryResult>,
    status: String,
    history: Vec<String>,
    cancel: Option<Cancellation>,
}
impl Workbench {
    fn new(window: &mut Window, cx: &mut Context<Self>) -> Self {
        let sql = cx.new(|cx| {
            let mut s = TextareaState::new(window, cx);
            s.set_value(data::CHART_SQL, window, cx);
            s
        });
        let offset = cx.new(|cx| {
            let mut s = InputState::new(window, cx);
            s.set_value("2.0", window, cx);
            s
        });
        let mut this = Self {
            sql,
            offset,
            offset_b: 2.0,
            viewport: None,
            demo_grid: true,
            demo_linear: true,
            demo_reference: true,
            selected: "alpha-1".into(),
            result: None,
            status: "Ready".into(),
            history: vec![],
            cancel: None,
        };
        this.execute(cx);
        this
    }
    fn execute(&mut self, cx: &mut Context<Self>) {
        if self.cancel.is_some() {
            return;
        }
        let sql = self.sql.read(cx).value().to_string();
        self.history.retain(|old| old != &sql);
        self.history.insert(0, sql.clone());
        self.history.truncate(8);
        let token = Cancellation::default();
        self.cancel = Some(token.clone());
        self.status = "Running on background worker… Cancel is available".into();
        self.result = None;
        self.viewport = None;
        let task = cx
            .background_executor()
            .spawn(async move { data::query(&sql, token) });
        cx.spawn(async move |this, cx| {
            let result = task.await;
            this.update(cx, |this, cx| {
                this.cancel = None;
                match result {
                    Ok(result) => {
                        this.status = format!(
                            "{} rows · {:.2} ms · cap {} rows / {} bytes{}",
                            result.rows.len(),
                            result.elapsed_ms,
                            result.row_limit,
                            result.byte_limit,
                            if result.truncated {
                                " · TRUNCATED"
                            } else {
                                ""
                            }
                        );
                        this.result = Some(result);
                    }
                    Err(e) => this.status = e.to_string(),
                }
                cx.notify();
            })
            .ok();
        })
        .detach();
        cx.notify();
    }
    fn set_sql(&mut self, sql: String, window: &mut Window, cx: &mut Context<Self>) {
        self.sql
            .update(cx, |state, cx| state.set_value(sql, window, cx));
    }
}
impl Drop for Workbench {
    fn drop(&mut self) {
        if let Some(token) = &self.cancel {
            token.cancel();
        }
    }
}

impl Render for Workbench {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let mut sidebar = div()
            .flex()
            .flex_col()
            .gap_3()
            .w(px(190.))
            .flex_shrink_0()
            .p_4()
            .bg(rgb(0x142033))
            .child(div().text_xl().child("HAWK SCOPE"))
            .child(
                div()
                    .text_sm()
                    .text_color(rgb(0x90a7bc))
                    .child("SYNTHETIC CATALOG"),
            );
        for robot in ["alpha", "beta"] {
            sidebar = sidebar.child(div().mt_3().child(format!("Robot {robot}")));
            for n in 1..=2 {
                let session = format!("{robot}-{n}");
                let target = session.clone();
                sidebar = sidebar.child(
                    Button::new(SharedString::from(session.clone()))
                        .label(format!(
                            "{} {session}",
                            if self.selected == session {
                                "●"
                            } else {
                                "○"
                            }
                        ))
                        .on_click(cx.listener(move |this, _, window, cx| {
                            if this.cancel.is_some() {
                                return;
                            }
                            this.selected = target.clone();
                            this.set_sql(data::CHART_SQL.replace("alpha-1", &target), window, cx);
                            this.execute(cx);
                        })),
                );
            }
        }
        sidebar =
            sidebar.child(div().mt_4().text_sm().child(
                "2 robots · 4 sessions\n64 samples · 8 recordings\nRaw time is never shifted",
            ));
        let busy = self.cancel.is_some();
        let controls = div()
            .flex()
            .gap_2()
            .child(
                Button::new("run")
                    .primary()
                    .label("Run SQL")
                    .disabled(busy)
                    .on_click(cx.listener(|this, _, _, cx| this.execute(cx))),
            )
            .child(
                Button::new("cancel")
                    .label("Cancel")
                    .disabled(!busy)
                    .on_click(cx.listener(|this, _, _, cx| {
                        if let Some(token) = &this.cancel {
                            token.cancel();
                            this.status = "Cancelling…".into();
                            cx.notify();
                        }
                    })),
            )
            .child(
                Button::new("slow")
                    .label("Slow query demo")
                    .disabled(busy)
                    .on_click(cx.listener(|this, _, window, cx| {
                        this.set_sql(data::SLOW_SQL.into(), window, cx);
                        this.execute(cx);
                    })),
            )
            .child(
                Button::new("restore")
                    .label("Chart fixture")
                    .disabled(busy)
                    .on_click(cx.listener(|this, _, window, cx| {
                        this.set_sql(
                            data::CHART_SQL.replace("alpha-1", &this.selected),
                            window,
                            cx,
                        );
                        this.execute(cx);
                    })),
            );
        let mut table = div()
            .id("results")
            .flex_shrink_0()
            .overflow_scroll()
            .h(px(200.))
            .border_1()
            .border_color(rgb(0x33445c))
            .p_2()
            .font_family("Consolas")
            .text_sm();
        if let Some(result) = &self.result {
            let row = |cells: Vec<String>| {
                div().flex().children(cells.into_iter().map(|cell| {
                    div()
                        .w(px(135.))
                        .flex_shrink_0()
                        .overflow_hidden()
                        .child(cell)
                }))
            };
            table = table.child(row(result.columns.clone()).text_color(rgb(0x72d8ca)));
            if result.rows.is_empty() {
                table = table.child("No rows match this query.");
            }
            for values in &result.rows {
                table = table.child(row(values
                    .iter()
                    .map(|v| {
                        v.as_str()
                            .map(str::to_owned)
                            .unwrap_or_else(|| v.to_string())
                    })
                    .collect()));
            }
        } else {
            table = table.child("No current result");
        }
        let mut plot = div()
            .flex_shrink_0()
            .flex()
            .flex_col()
            .gap_2()
            .child("NUMERIC TELEMETRY - Kit Plot / Line / Axis / Grid - reference = 2.5");
        if let Some(result) = &self.result {
            match chart::series(result, self.offset_b)
                .and_then(|series| chart::Viewport::fit(&series).map(|fit| (series, fit)))
            {
                Ok((series, fit)) => {
                    let viewport = self.viewport.unwrap_or(fit);
                    plot = plot.child(div().flex().gap_4().children(
                        series.iter().enumerate().map(|(i, s)| {
                            div()
                                .text_sm()
                                .text_color(rgb(COLORS[i % 4]))
                                .child(s.label.clone())
                        }),
                    ));
                    plot = plot.child(format!("Elapsed time {:.2} to {:.2} s - hover within 30 px of a sample - gaps stay separate", viewport.x[0],viewport.x[1]));
                    let mut domains = div().flex().gap_2().child("App viewport:");
                    for (id, label, factor, pan) in [
                        ("zin", "Zoom +", 0.5, 0.),
                        ("zout", "Zoom -", 2., 0.),
                        ("left", "Pan left", 1., -0.25),
                        ("right", "Pan right", 1., 0.25),
                    ] {
                        domains = domains.child(Button::new(id).label(label).on_click(
                            cx.listener(move |this, _, _, cx| {
                                this.viewport = Some(viewport.zoom(factor).pan(pan));
                                cx.notify();
                            }),
                        ));
                    }
                    domains = domains.child(Button::new("reset-view").label("Reset").on_click(
                        cx.listener(|this, _, _, cx| {
                            this.viewport = None;
                            cx.notify();
                        }),
                    ));
                    plot = plot
                        .child(domains)
                        .child(div().h(px(230.)).flex_shrink_0().child(TelemetryPlot {
                            series,
                            viewport,
                            offset_b: self.offset_b,
                            hovered: None,
                        }));
                }
                Err(error) => plot = plot.child(error),
            }
        }
        let mut demo = LineChart::new([1., 2., 1.5, 3.5, 2.5, 4., 3., 2.].into_iter().enumerate())
            .id("stock-demo")
            .x(|(i, _)| format!("#{i}"))
            .y(|(_, v)| *v)
            .name("Regular synthetic samples")
            .appear(false)
            .interactive(true)
            .dot()
            .y_domain(0., 5.)
            .y_axis(true)
            .x_tick_count(8)
            .y_tick_count(6)
            .y_tick_format(|v| format!("{v:.1}"))
            .grid(self.demo_grid)
            .grid_columns(8)
            .grid_dashed(true)
            .tooltip_title(|(i, _)| format!("Sample index #{i}").into())
            .tooltip_value(|_, v| format!("{v:.2} units").into());
        demo = if self.demo_linear {
            demo.linear()
        } else {
            demo.natural()
        };
        if self.demo_reference {
            demo = demo.reference_line(2.5);
        }
        let demo_controls = div()
            .flex()
            .gap_2()
            .child(
                Button::new("demo-grid")
                    .label(format!("Grid: {}", self.demo_grid))
                    .on_click(cx.listener(|this, _, _, cx| {
                        this.demo_grid = !this.demo_grid;
                        cx.notify();
                    })),
            )
            .child(
                Button::new("demo-curve")
                    .label(if self.demo_linear {
                        "Curve: linear"
                    } else {
                        "Curve: natural"
                    })
                    .on_click(cx.listener(|this, _, _, cx| {
                        this.demo_linear = !this.demo_linear;
                        cx.notify();
                    })),
            )
            .child(
                Button::new("demo-ref")
                    .label(format!("Reference: {}", self.demo_reference))
                    .on_click(cx.listener(|this, _, _, cx| {
                        this.demo_reference = !this.demo_reference;
                        cx.notify();
                    })),
            );
        let stock = div()
            .flex_shrink_0()
            .flex()
            .flex_col()
            .gap_2()
            .child(
                "STOCK KIT LINECHART - synthetic sample index (equally spaced; not elapsed time)",
            )
            .child(demo_controls)
            .child(div().h(px(190.)).flex_shrink_0().child(demo));
        let offset = div()
            .flex()
            .items_center()
            .gap_2()
            .child("Recording B offset (s)")
            .child(div().w(px(110.)).child(Input::new(&self.offset)))
            .child(
                Button::new("offset")
                    .label("Apply offset")
                    .on_click(cx.listener(|this, _, _, cx| {
                        match this.offset.read(cx).value().parse::<f64>() {
                            Ok(v) if v.is_finite() && v.abs() <= 1e9 => {
                                this.offset_b = v;
                                this.viewport = None;
                            }
                            _ => this.status = "Offset must be finite seconds within ±1e9".into(),
                        };
                        cx.notify();
                    })),
            );
        let mut history = div()
            .flex()
            .flex_col()
            .gap_1()
            .child("RECENT QUERIES · click to rerun");
        for (i, sql) in self.history.iter().enumerate() {
            let sql = sql.clone();
            history = history.child(
                Button::new(("history", i))
                    .label(sql.chars().take(100).collect::<String>())
                    .disabled(busy)
                    .on_click(cx.listener(move |this, _, window, cx| {
                        this.set_sql(sql.clone(), window, cx);
                        this.execute(cx);
                    })),
            );
        }
        div().size_full().flex().bg(rgb(0x0e1726)).text_color(rgb(0xe6eef5)).child(sidebar)
            .child(div().id("workbench").flex_1().h_full().overflow_y_scroll().p_5().flex().flex_col().gap_3()
                .child(div().text_2xl().child("Telemetry workbench"))
                .child("Synthetic fixture · read-only SQLite · ordered samples required for charts")
                .child(Textarea::new(&self.sql).h(px(95.)).flex_shrink_0()).child(controls)
                .child(div().text_color(rgb(0xf2b66d)).child(self.status.clone())).child(table)
                .child(offset).child(plot).child(stock).child(history))
    }
}
pub fn run() {
    gpui_kit::application().run(|cx| {
        gpui_kit::init(cx);
        gpui_kit::component::Theme::change(gpui_kit::component::ThemeMode::Dark, None, cx);
        gpui_kit::open_window(
            WindowOptions {
                window_bounds: Some(WindowBounds::Windowed(Bounds::centered(
                    None,
                    size(px(1200.), px(900.)),
                    cx,
                ))),
                titlebar: Some(TitlebarOptions {
                    title: Some("Hawk Scope · Synthetic GPUI prototype".into()),
                    ..Default::default()
                }),
                ..Default::default()
            },
            cx,
            |window, cx| cx.new(|cx| Workbench::new(window, cx)),
        )
        .expect("open GPUI window");
        cx.activate(true);
    });
}
