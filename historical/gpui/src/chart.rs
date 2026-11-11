//! Numeric plotting coordinates; no GPUI dependencies or raw timestamp mutation.
use crate::data::QueryResult;
use std::collections::BTreeMap;
#[derive(Debug, Clone, PartialEq)]
pub struct Series {
    pub label: String,
    pub recording: String,
    pub segments: Vec<Vec<(f64, f64)>>,
}
impl Series {
    pub fn raw_time(&self, aligned: f64, offset_b: f64) -> f64 {
        aligned - if self.recording == "B" { offset_b } else { 0. }
    }
}
pub fn series(result: &QueryResult, offset_b: f64) -> Result<Vec<Series>, String> {
    if !offset_b.is_finite() {
        return Err("Offset must be a finite number of seconds".into());
    }
    let index = |name: &str| {
        result
            .columns
            .iter()
            .position(|c| c == name)
            .ok_or_else(|| {
                format!("Chart requires recording, time_s, value, gap columns (missing {name})")
            })
    };
    let (rec, time, value, gap) = (
        index("recording")?,
        index("time_s")?,
        index("value")?,
        index("gap")?,
    );
    let mut groups: BTreeMap<String, (Series, Option<f64>, bool)> = BTreeMap::new();
    for row in &result.rows {
        let recording = row[rec].as_str().ok_or("recording must be text")?;
        let context = ["robot", "session"]
            .iter()
            .filter_map(|name| result.columns.iter().position(|c| c == name))
            .map(|i| row[i].as_str().unwrap_or("?"))
            .collect::<Vec<_>>()
            .join(" / ");
        let label = format!("{context} / {recording}");
        let (s, previous, broken) = groups.entry(label.clone()).or_insert_with(|| {
            (
                Series {
                    label,
                    recording: recording.to_owned(),
                    segments: vec![],
                },
                None,
                true,
            )
        });
        let t = row[time]
            .as_f64()
            .filter(|v| v.is_finite())
            .ok_or("time_s must be finite numeric seconds")?;
        let gap_marker = row[gap]
            .as_f64()
            .filter(|v| v.is_finite())
            .ok_or("gap must be a finite numeric marker (zero or nonzero)")?;
        let Some(v) = row[value].as_f64().filter(|v| v.is_finite()) else {
            if !row[value].is_null() {
                return Err("value must be numeric or null".into());
            }
            *broken = true;
            *previous = Some(t);
            continue;
        };
        let x = t + if recording == "B" { offset_b } else { 0.0 };
        if !x.is_finite() {
            return Err("Offset overflows plotted time".into());
        }
        if *broken || previous.is_some_and(|p| t < p) || gap_marker != 0.0 {
            s.segments.push(Vec::new());
        }
        s.segments.last_mut().unwrap().push((x, v));
        *previous = Some(t);
        *broken = false;
    }
    Ok(groups.into_values().map(|(s, _, _)| s).collect())
}
/// Application-owned numeric viewport. Empty and constant data get usable domains.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Viewport {
    pub x: [f64; 2],
    pub y: [f64; 2],
}
impl Viewport {
    pub fn fit(series: &[Series]) -> Result<Self, String> {
        let mut x = [f64::INFINITY, f64::NEG_INFINITY];
        let mut y = x;
        for &(t, v) in series.iter().flat_map(|s| s.segments.iter().flatten()) {
            x = [x[0].min(t), x[1].max(t)];
            y = [y[0].min(v), y[1].max(v)];
        }
        fn safe(mut d: [f64; 2]) -> Result<[f64; 2], String> {
            if d == [f64::INFINITY, f64::NEG_INFINITY] {
                return Ok([0., 1.]);
            }
            if !d[0].is_finite() || !d[1].is_finite() || !(d[1] - d[0]).is_finite() {
                return Err("Chart range exceeds finite numeric scale support".into());
            }
            if d[0] == d[1] {
                let pad = (d[0].abs() * 0.01).max(0.5);
                d = [(d[0] - pad).max(-f64::MAX), (d[1] + pad).min(f64::MAX)];
            }
            Ok(d)
        }
        Ok(Self {
            x: safe(x)?,
            y: safe(y)?,
        })
    }
    fn with_x(self, x: [f64; 2]) -> Self {
        if x[0].is_finite() && x[1].is_finite() && x[0] < x[1] && (x[1] - x[0]).is_finite() {
            Self { x, ..self }
        } else {
            self
        }
    }
    pub fn zoom(self, factor: f64) -> Self {
        let center = self.x[0] + (self.x[1] - self.x[0]) / 2.;
        let half = (self.x[1] - self.x[0]) / 2. * factor;
        self.with_x([center - half, center + half])
    }
    pub fn pan(self, fraction: f64) -> Self {
        let delta = (self.x[1] - self.x[0]) * fraction;
        self.with_x([self.x[0] + delta, self.x[1] + delta])
    }
    pub fn contains(&self, (x, y): (f64, f64)) -> bool {
        x >= self.x[0] && x <= self.x[1] && y >= self.y[0] && y <= self.y[1]
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::data::{CHART_SQL, Cancellation, query};
    #[test]
    fn raw_time_uses_exact_recording_identity_not_label_suffix() {
        let result = query("SELECT 'sensor / B' AS recording, 1.0 AS time_s, 3.0 AS value, 0 AS gap UNION ALL SELECT 'B', 1.0, 4.0, 0", Cancellation::default()).unwrap();
        let rows = result.rows.clone();
        let series = series(&result, 2.).unwrap();
        let sensor = series.iter().find(|s| s.recording == "sensor / B").unwrap();
        let b = series.iter().find(|s| s.recording == "B").unwrap();
        assert!(sensor.label.ends_with(" / B"));
        assert_eq!(sensor.segments[0][0].0, 1.);
        assert_eq!(sensor.raw_time(sensor.segments[0][0].0, 2.), 1.);
        assert_eq!(b.segments[0][0].0, 3.);
        assert_eq!(b.raw_time(b.segments[0][0].0, 2.), 1.);
        assert_eq!(result.rows, rows);
    }
    #[test]
    fn real_gap_markers_preserve_breaks_and_unsupported_markers_error() {
        let integer_result = query(CHART_SQL, Cancellation::default()).unwrap();
        let real_sql = CHART_SQL.replace("value, gap", "value, CAST(gap AS REAL) AS gap");
        let real_result = query(&real_sql, Cancellation::default()).unwrap();
        assert_eq!(
            series(&real_result, 0.0).unwrap(),
            series(&integer_result, 0.0).unwrap()
        );
        for marker in ["'unsupported'", "NULL"] {
            let sql = CHART_SQL.replace("value, gap", &format!("value, {marker} AS gap"));
            let result = query(&sql, Cancellation::default()).unwrap();
            assert_eq!(
                series(&result, 0.0).unwrap_err(),
                "gap must be a finite numeric marker (zero or nonzero)"
            );
        }
    }
    #[test]
    fn numeric_spacing_breaks_offset_and_raw_preservation() {
        let result = query(CHART_SQL, Cancellation::default()).unwrap();
        let before = result.rows.clone();
        let s = series(&result, 2.0).unwrap();
        assert_eq!(s.len(), 2);
        assert_eq!(
            s[0].segments,
            vec![
                vec![(0.0, 1.0), (0.1, 2.0), (1.7, 3.0)],
                vec![(3.0, 2.0)],
                vec![(3.2, 4.0)],
                vec![(0.0, 1.5), (0.4, 2.5)]
            ]
        );
        assert_eq!(s[1].segments[0], vec![(2.0, 1.5), (2.1, 2.5), (3.7, 3.5)]);
        assert_eq!(result.rows, before);
        assert!(series(&result, f64::NAN).is_err());
        assert!(series(&query("SELECT 1", Cancellation::default()).unwrap(), 0.0).is_err());
    }
}

/// Select only actual visible samples, using the same pixel projection as marks.
pub fn nearest_visible(
    points: impl IntoIterator<Item = (usize, (f64, f64), (f32, f32))>,
    viewport: Viewport,
    cursor: (f32, f32),
    radius: f32,
) -> Option<usize> {
    points
        .into_iter()
        .filter(|(_, p, _)| viewport.contains(*p))
        .map(|(i, _, p)| (i, (p.0 - cursor.0).powi(2) + (p.1 - cursor.1).powi(2)))
        .filter(|(_, d)| *d <= radius * radius)
        .min_by(|a, b| a.1.total_cmp(&b.1))
        .map(|(i, _)| i)
}
#[cfg(test)]
mod viewport_tests {
    use super::*;
    #[test]
    fn empty_constant_and_viewport_round_trip() {
        assert_eq!(
            Viewport::fit(&[]).unwrap(),
            Viewport {
                x: [0., 1.],
                y: [0., 1.]
            }
        );
        let v = Viewport::fit(&[Series {
            label: "x".into(),
            recording: "x".into(),
            segments: vec![vec![(2., 3.)]],
        }])
        .unwrap();
        assert!(v.x[0] < 2. && v.x[1] > 2. && v.y[0] < 3. && v.y[1] > 3.);
        assert_eq!(v.zoom(0.5).zoom(2.), v);
        assert_eq!(v.pan(0.25).pan(-0.25), v);
    }
    #[test]
    fn nearest_excludes_hidden_and_does_not_interpolate_gaps() {
        let v = Viewport {
            x: [0., 10.],
            y: [0., 10.],
        };
        let points = vec![
            (0, (-1., 5.), (49., 50.)),
            (1, (1., 5.), (10., 50.)),
            (2, (9., 5.), (90., 50.)),
        ];
        assert_eq!(nearest_visible(points.clone(), v, (50., 50.), 30.), None);
        assert_eq!(nearest_visible(points.clone(), v, (12., 50.), 30.), Some(1));
        assert_eq!(nearest_visible(points, v, (88., 50.), 30.), Some(2));
    }
}

#[cfg(test)]
mod extreme_tests {
    use super::*;
    #[test]
    fn extreme_constant_and_repeated_zoom_remain_finite_ordered() {
        let mut v = Viewport::fit(&[Series {
            label: "x".into(),
            recording: "x".into(),
            segments: vec![vec![(f64::MAX, f64::MAX)]],
        }])
        .unwrap();
        for _ in 0..2000 {
            v = v.zoom(0.5);
            assert!(v.x[0].is_finite() && v.x[1].is_finite() && v.x[0] < v.x[1]);
        }
        assert!(
            Viewport::fit(&[Series {
                label: "x".into(),
                recording: "x".into(),
                segments: vec![vec![(-f64::MAX, 0.), (f64::MAX, 1.)]]
            }])
            .is_err()
        );
    }
}
