//! Numeric telemetry assembled from GPUI Kit plotting primitives.
use gpui_kit::component::plot::{
    AxisLabelSide, AxisText, Curve, Grid, IntoPlot, Plot, PlotAxis,
    scale::{Scale, ScaleLinear},
    shape::Line,
    tooltip::{CrossLine, Dot, Tooltip, TooltipState},
};
use gpui_kit::{prelude::*, *};
use hawk_scope::chart::{Series, Viewport};

fn ticks(domain: [f64; 2]) -> impl Iterator<Item = f64> {
    (0..=4).map(move |i| domain[0] + (domain[1] - domain[0]) * (i as f64 / 4.))
}

pub const COLORS: [u32; 4] = [0x72d8ca, 0xf2b66d, 0xa9a3ff, 0xff83a8];
#[derive(IntoPlot)]
pub struct TelemetryPlot {
    pub series: Vec<Series>,
    pub viewport: Viewport,
    pub offset_b: f64,
    pub hovered: Option<usize>,
}
impl TelemetryPlot {
    fn geometry(
        &self,
        bounds: Bounds<Pixels>,
    ) -> (Bounds<Pixels>, ScaleLinear<f64>, ScaleLinear<f64>) {
        let area = Bounds::new(
            bounds.origin + point(px(48.), px(10.)),
            size(
                (bounds.size.width - px(65.)).max(px(1.)),
                (bounds.size.height - px(35.)).max(px(1.)),
            ),
        );
        let x = ScaleLinear::new(self.viewport.x, [0., area.size.width.as_f32()]);
        let y = ScaleLinear::new(self.viewport.y, [area.size.height.as_f32(), 0.]);
        (area, x, y)
    }
    fn sample(&self, index: usize) -> Option<(usize, &(f64, f64))> {
        self.series
            .iter()
            .enumerate()
            .flat_map(|(i, s)| s.segments.iter().flatten().map(move |p| (i, p)))
            .nth(index)
    }
}
impl Plot for TelemetryPlot {
    fn hover(
        &mut self,
        hover: Option<&gpui_kit::component::plot::PlotHover>,
        _: &mut Window,
        _: &mut App,
    ) {
        self.hovered = hover.filter(|h| h.is_hovered()).map(|h| h.state().index);
    }
    fn id(&self) -> Option<ElementId> {
        Some("numeric-telemetry".into())
    }
    fn paint(&mut self, bounds: Bounds<Pixels>, window: &mut Window, cx: &mut App) {
        let (area, x, y) = self.geometry(bounds);
        Grid::new()
            .x(ticks(self.viewport.x).filter_map(|v| x.tick(&v)))
            .y(ticks(self.viewport.y).filter_map(|v| y.tick(&v)))
            .stroke(rgb(0x33445c))
            .dash_array(&[px(3.), px(3.)])
            .paint(&area, window);
        PlotAxis::new()
            .x(area.size.height)
            .y(0.)
            .y_axis(true)
            .y_label_side(AxisLabelSide::Start)
            .stroke(rgb(0x90a7bc))
            .x_label(ticks(self.viewport.x).map(|v| {
                AxisText::new(
                    format!("{v:.2}s"),
                    px(x.tick(&v).unwrap()),
                    rgb(0x90a7bc).into(),
                )
                .align(TextAlign::Center)
            }))
            .y_label(ticks(self.viewport.y).map(|v| {
                AxisText::new(
                    format!("{v:.2}"),
                    px(y.tick(&v).unwrap()),
                    rgb(0x90a7bc).into(),
                )
                .align(TextAlign::Right)
            }))
            .paint(&area, window, cx);
        // Content masking clips crossing lines even if neither endpoint is visible.
        window.with_content_mask(Some(ContentMask { bounds: area }), |window| {
            for (i, s) in self.series.iter().enumerate() {
                for segment in &s.segments {
                    let (x, y) = (x.clone(), y.clone());
                    Line::new()
                        .data(segment.clone())
                        .x(move |p| x.tick(&p.0))
                        .y(move |p| y.tick(&p.1))
                        .curve(Curve::Linear)
                        .stroke(rgb(COLORS[i % 4]))
                        .stroke_width(2.)
                        .dot()
                        .dot_size(5.)
                        .dot_fill(rgb(COLORS[i % 4]))
                        .paint(&area, window);
                }
            }
            // Explicit high-contrast Kit Grid crosshair, driven by Kit hover state.
            if let Some((_, p)) = self
                .hovered
                .and_then(|i| self.sample(i))
                .filter(|(_, p)| self.viewport.contains(**p))
            {
                Grid::new()
                    .x(x.tick(&p.0))
                    .y(y.tick(&p.1))
                    .stroke(rgb(0xd8e5f0))
                    .dash_array(&[px(4.), px(4.)])
                    .paint(&area, window);
            }
            if let Some(tick) = y.tick(&2.5) {
                Grid::new()
                    .y([tick])
                    .stroke(rgb(0xa9a3ff))
                    .dash_array(&[px(7.), px(4.)])
                    .paint(&area, window);
            }
        });
    }
    fn tooltip_state(
        &self,
        position: Point<Pixels>,
        bounds: Bounds<Pixels>,
        _: &App,
    ) -> Option<TooltipState> {
        let (area, x, y) = self.geometry(bounds);
        let origin = area.origin - bounds.origin;
        let local = position - origin;
        if local.x < px(0.)
            || local.y < px(0.)
            || local.x > area.size.width
            || local.y > area.size.height
        {
            return None;
        }
        let projected = self
            .series
            .iter()
            .flat_map(|s| s.segments.iter().flatten())
            .enumerate()
            .filter_map(|(i, p)| {
                Some((
                    i,
                    *p,
                    (
                        x.tick(&p.0)? + origin.x.as_f32(),
                        y.tick(&p.1)? + origin.y.as_f32(),
                    ),
                ))
            });
        let index = hawk_scope::chart::nearest_visible(
            projected,
            self.viewport,
            (position.x.as_f32(), position.y.as_f32()),
            30.,
        )?;
        let (_, p) = self.sample(index)?;
        let dot = point(px(x.tick(&p.0)?), px(y.tick(&p.1)?)) + origin;
        Some(TooltipState::new(index, dot, vec![dot]))
    }
    fn tooltip(
        &self,
        state: &TooltipState,
        cursor: Point<Pixels>,
        bounds: Bounds<Pixels>,
        _: &mut Window,
        _: &mut App,
    ) -> Option<AnyElement> {
        let (i, p) = self.sample(state.index)?;
        // A lingering overlay must not survive a changed viewport at its old projection.
        if !self.viewport.contains(*p) {
            return None;
        }
        let (area, x, y) = self.geometry(bounds);
        let origin = area.origin - bounds.origin;
        let dot = point(px(x.tick(&p.0)?), px(y.tick(&p.1)?)) + origin;
        let color: Hsla = rgb(COLORS[i % 4]).into();
        let raw = self.series[i].raw_time(p.0, self.offset_b);
        Some(
            Tooltip::new(cursor, bounds.size)
                .gap(px(10.))
                .glide(false)
                .title(self.series[i].label.clone())
                .row(color, "Value", format!("{}", p.1))
                .plain_row("Raw time", format!("{raw:.3} s"))
                .plain_row("Aligned time", format!("{:.3} s", p.0))
                .cross_line(
                    CrossLine::new(dot)
                        .both()
                        .span(10., area.size.height.as_f32())
                        .h_span(48., area.size.width.as_f32()),
                )
                .dots([Dot::new(dot).fill(color).size(7.).halo(15.)])
                .into_any_element(),
        )
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[::core::prelude::v1::test]
    fn large_valid_domain_ticks_and_projections_stay_finite() {
        let domain = [0., 1e308];
        let scale = ScaleLinear::new(domain, [0., 400.]);
        let values = ticks(domain).collect::<Vec<_>>();
        assert_eq!(values.len(), 5);
        for (i, value) in values.iter().enumerate() {
            assert!(value.is_finite());
            let projected = scale.tick(value).unwrap();
            assert!(projected.is_finite());
            assert_eq!(projected, i as f32 * 100.);
        }
    }
    #[::core::prelude::v1::test]
    fn crossing_segments_keep_both_outside_endpoints_for_mask_clipping() {
        let plot = TelemetryPlot {
            series: vec![Series {
                label: "A".into(),
                recording: "A".into(),
                segments: vec![vec![(-1., 2.), (3., 2.)]],
            }],
            viewport: Viewport {
                x: [0., 2.],
                y: [0., 4.],
            },
            offset_b: 0.,
            hovered: None,
        };
        let (area, x, y) =
            plot.geometry(Bounds::new(point(px(0.), px(0.)), size(px(465.), px(235.))));
        assert_eq!(x.tick(&-1.), Some(-200.));
        assert_eq!(x.tick(&3.), Some(600.));
        assert_eq!(area.size.width, px(400.));
        assert_eq!(y.tick(&2.), Some(100.));
        // Marks receive the complete segment; the GPUI content mask clips the crossing.
        assert_eq!(plot.series[0].segments[0].len(), 2);
        assert!(!plot.viewport.contains((-1., 2.)));
        assert!(!plot.viewport.contains((3., 2.)));
    }
}
