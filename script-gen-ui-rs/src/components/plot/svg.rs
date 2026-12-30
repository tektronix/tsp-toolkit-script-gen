//! Hand-rolled SVG rendering of a single 'hv' step trace, replacing the
//! Plotly layout used by the Angular plots (height 150, margins l40 r20 b17
//! t10, ten vertical grid divisions, four horizontal ones).

use dioxus::prelude::*;

use super::data::Trace;
use crate::util::si::format_tick;

pub const PLOT_HEIGHT: f64 = 150.0;
const MARGIN_LEFT: f64 = 40.0;
const MARGIN_RIGHT: f64 = 20.0;
const MARGIN_BOTTOM: f64 = 17.0;
const MARGIN_TOP: f64 = 10.0;
const X_DIVISIONS: usize = 10;
const Y_DIVISIONS: usize = 4;

/// Builds the SVG path for an 'hv' (horizontal-then-vertical) step line.
#[must_use]
pub fn step_path(points: &[(f64, f64)]) -> String {
    use std::fmt::Write as _;

    let mut path = String::new();
    let mut prev_y = None;
    for (i, (x, y)) in points.iter().enumerate() {
        if i == 0 {
            let _ = write!(path, "M{x:.2} {y:.2}");
        } else {
            let _ = write!(path, "H{x:.2}");
            if prev_y != Some(*y) {
                let _ = write!(path, "V{y:.2}");
            }
        }
        prev_y = Some(*y);
    }
    path
}

#[derive(Debug, Clone, Copy)]
struct Scale {
    x0: f64,
    x1: f64,
    y0: f64,
    y1: f64,
    x_max: f64,
    y_min: f64,
    y_max: f64,
}

impl Scale {
    fn x(&self, v: f64) -> f64 {
        if self.x_max <= 0.0 {
            return self.x0;
        }
        self.x0 + (v / self.x_max) * (self.x1 - self.x0)
    }

    fn y(&self, v: f64) -> f64 {
        let span = self.y_max - self.y_min;
        if span <= 0.0 || !span.is_finite() {
            return f64::midpoint(self.y0, self.y1);
        }
        self.y1 - ((v - self.y_min) / span) * (self.y1 - self.y0)
    }
}

#[component]
pub fn StepPlot(
    trace: Trace,
    x_max: f64,
    tick_difference: f64,
    unit: String,
    color: String,
    width: f64,
    plot_id: String,
) -> Element {
    let scale = Scale {
        x0: MARGIN_LEFT,
        x1: (width - MARGIN_RIGHT).max(MARGIN_LEFT + 1.0),
        y0: MARGIN_TOP,
        y1: PLOT_HEIGHT - MARGIN_BOTTOM,
        x_max,
        y_min: trace.y_min,
        y_max: trace.y_max,
    };

    let plot_width = (scale.x1 - scale.x0).max(1.0);
    let trace = trace.downsampled(plot_width as usize);
    let points: Vec<(f64, f64)> = trace
        .x
        .iter()
        .zip(trace.y.iter())
        .map(|(x, y)| (scale.x(*x), scale.y(*y)))
        .collect();
    let path = step_path(&points);

    let x_ticks: Vec<(f64, String)> = (0..=X_DIVISIONS)
        .map(|i| {
            let v = i as f64 * tick_difference;
            (scale.x(v), format_tick(v, "s"))
        })
        .collect();
    let y_grid: Vec<f64> = (0..=Y_DIVISIONS)
        .map(|i| scale.y0 + (scale.y1 - scale.y0) * i as f64 / Y_DIVISIONS as f64)
        .collect();
    let y_labels = [
        (scale.y1, format_tick(trace.y_min, &unit)),
        (scale.y0, format_tick(trace.y_max, &unit)),
    ];
    let clip_id = format!("clip-{plot_id}");

    rsx! {
        svg {
            class: "plot-svg",
            width: "{width}",
            height: "{PLOT_HEIGHT}",
            view_box: "0 0 {width} {PLOT_HEIGHT}",
            font_family: "Roboto, \"Helvetica Neue\", sans-serif",
            font_size: "9",
            defs {
                clipPath { id: "{clip_id}",
                    rect {
                        x: "{scale.x0}",
                        y: "{scale.y0}",
                        width: "{scale.x1 - scale.x0}",
                        height: "{scale.y1 - scale.y0}",
                    }
                }
            }
            g { class: "plot-grid",
                for (i, (x, _)) in x_ticks.iter().enumerate() {
                    line {
                        key: "xg{i}",
                        x1: "{x}", x2: "{x}",
                        y1: "{scale.y0}", y2: "{scale.y1}",
                        stroke: "lightgrey",
                        stroke_width: "0.5",
                        stroke_dasharray: "1 2",
                    }
                }
                for (i, y) in y_grid.iter().enumerate() {
                    line {
                        key: "yg{i}",
                        x1: "{scale.x0}", x2: "{scale.x1}",
                        y1: "{y}", y2: "{y}",
                        stroke: "lightgrey",
                        stroke_width: "0.3",
                        stroke_dasharray: "1 2",
                    }
                }
            }
            line {
                class: "plot-axis",
                x1: "{scale.x0}", x2: "{scale.x1}",
                y1: "{scale.y1}", y2: "{scale.y1}",
                stroke: "var(--vscode-editor-foreground)",
                stroke_width: "1",
            }
            line {
                class: "plot-axis",
                x1: "{scale.x0}", x2: "{scale.x1}",
                y1: "{scale.y0}", y2: "{scale.y0}",
                stroke: "var(--vscode-editor-foreground)",
                stroke_width: "1",
            }
            g { class: "plot-ticks", fill: "var(--vscode-editor-foreground)",
                for (i, (x, label)) in x_ticks.iter().enumerate() {
                    text {
                        key: "xt{i}",
                        x: "{x}",
                        y: "{PLOT_HEIGHT - 4.0}",
                        text_anchor: "middle",
                        "{label}"
                    }
                }
                for (i, (y, label)) in y_labels.iter().enumerate() {
                    text {
                        key: "yt{i}",
                        x: "{scale.x0 - 3.0}",
                        y: "{y}",
                        text_anchor: "end",
                        dominant_baseline: "middle",
                        "{label}"
                    }
                }
            }
            path {
                class: "plot-trace",
                clip_path: "url(#{clip_id})",
                d: "{path}",
                fill: "none",
                stroke: "{color}",
                stroke_width: "2",
                stroke_linejoin: "miter",
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::step_path;

    #[test]
    fn hv_path_skips_redundant_verticals() {
        let path = step_path(&[(0.0, 10.0), (5.0, 10.0), (10.0, 20.0)]);
        assert_eq!(path, "M0.00 10.00H5.00H10.00V20.00");
    }
}
