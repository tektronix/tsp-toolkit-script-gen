//! Pure computation of the preview traces, ported from the Plotly-based
//! `plot-container`, `plot-bias`, `plot-step` and `plot-sweep` components.

use std::cmp::Ordering;

use crate::model::sweep::MAX_POINT_COUNT;
use crate::model::{BiasChannel, ParameterFloat, StepChannel, SweepChannel, SweepConfig};
use crate::util::plot::{compute_max_range, compute_min_range, min_max_downsample};
use crate::util::si::parse_to_decimal;
use crate::util::timing::{total_time, MeasureMode, TimingInput};

/// Shared horizontal axis for every plot: one entry per step boundary.
#[derive(Debug, Clone, PartialEq)]
pub struct XAxis {
    /// Step boundary times, `step_points + 1` entries starting at 0.
    pub data: Vec<f64>,
    /// Spacing between the ten vertical grid lines.
    pub tick_difference: f64,
    pub total_time_per_step: f64,
}

impl XAxis {
    #[must_use]
    pub fn x_max(&self) -> f64 {
        self.tick_difference * 10.0
    }
}

/// A single 'hv' step trace plus its vertical range.
#[derive(Debug, Clone, PartialEq)]
pub struct Trace {
    pub x: Vec<f64>,
    pub y: Vec<f64>,
    pub y_min: f64,
    pub y_max: f64,
}

impl Trace {
    /// Reduces the trace to about `target_len` points, keeping the min/max of
    /// each bin (as the Angular plots did when exceeding the pixel width).
    #[must_use]
    pub fn downsampled(mut self, target_len: usize) -> Self {
        if target_len > 0 && self.y.len() > target_len {
            self.y = min_max_downsample(&self.y, target_len);
            self.x = min_max_downsample(&self.x, target_len);
        }
        self
    }
}

/// Picks the measurement mode and value based on the device that owns the
/// first sweep, step or bias channel.
fn measure_mode(config: &SweepConfig) -> (MeasureMode, f64) {
    let timing = &config.global_parameters.sweep_timing_config;
    let id = config
        .sweep_channels
        .first()
        .map(|c| {
            c.start_stop_channel
                .common_chan_attributes
                .device_id
                .as_str()
        })
        .or_else(|| {
            config.step_channels.first().map(|c| {
                c.start_stop_channel
                    .common_chan_attributes
                    .device_id
                    .as_str()
            })
        })
        .or_else(|| {
            config
                .bias_channels
                .first()
                .map(|c| c.common_chan_attributes.device_id.as_str())
        })
        .unwrap_or("");

    let mut mode = if timing.smu_timing.nplc_type.value == "NPLC" {
        MeasureMode::Nplc
    } else {
        MeasureMode::Aperture
    };
    let mut value = 0.0;

    if id.contains("smu") {
        match timing.smu_timing.nplc_type.value.as_str() {
            "NPLC" => {
                mode = MeasureMode::Nplc;
                value = timing.smu_timing.nplc.value;
            }
            "Aperture" => {
                mode = MeasureMode::Aperture;
                value = timing.smu_timing.aperture.value;
            }
            _ => {}
        }
    } else if id.contains("psu") {
        mode = MeasureMode::Aperture;
        value = match timing.psu_timing.rate.value.as_str() {
            "Fast" => timing.psu_timing.rate_fast,
            "Normal" => timing.psu_timing.rate_normal,
            _ => 0.0,
        };
    }
    (mode, value)
}

fn minimum_step_points(config: &SweepConfig) -> i32 {
    if config.step_channels.is_empty() {
        1
    } else {
        2
    }
}

#[must_use]
pub fn compute_x_axis(config: &SweepConfig) -> XAxis {
    let (mode, value) = measure_mode(config);
    let timing = &config.global_parameters.sweep_timing_config;
    let input = TimingInput {
        mode,
        num_meas: f64::from(timing.measure_count.value),
        overhead: config.global_parameters.overhead_time,
        line_freq: config.global_parameters.line_frequency,
        value,
        source_delay: timing.smu_timing.source_delay.value,
        meas_delay: timing.smu_timing.measure_delay.value,
        step_to_sweep_delay: config.step_global_parameters.step_to_sweep_delay.value,
        sweep_points: f64::from(config.sweep_global_parameters.sweep_points.value),
    };
    let total_time_per_step = total_time(&input);
    let points = config
        .step_global_parameters
        .step_points
        .value
        .clamp(minimum_step_points(config), MAX_POINT_COUNT) as usize;

    if total_time_per_step.partial_cmp(&0.0) != Some(Ordering::Greater)
        || !total_time_per_step.is_finite()
    {
        // Matches the Angular fallback axis when no time can be computed.
        let data: Vec<f64> = (0..=10).map(|i| f64::from(i) * 1e-6).collect();
        return XAxis {
            tick_difference: 1e-6,
            data,
            total_time_per_step: 0.0,
        };
    }

    let data: Vec<f64> = (0..=points)
        .map(|i| i as f64 * total_time_per_step)
        .collect();
    let tick_difference = data.last().copied().unwrap_or(0.0) / 10.0;
    XAxis {
        data,
        tick_difference,
        total_time_per_step,
    }
}

fn list_values(list: &[ParameterFloat]) -> Vec<f64> {
    list.iter().map(|p| p.value).collect()
}

fn range_of(values: &[f64]) -> (f64, f64) {
    let min = values.iter().copied().fold(f64::INFINITY, f64::min);
    let max = values.iter().copied().fold(f64::NEG_INFINITY, f64::max);
    if min.is_finite() && max.is_finite() {
        (compute_min_range(min, max), compute_max_range(min, max))
    } else {
        (0.0, 1.0)
    }
}

/// Constant trace at the bias value; the vertical range spans ±source range.
#[must_use]
pub fn bias_trace(channel: &BiasChannel, axis: &XAxis) -> Trace {
    let attrs = &channel.common_chan_attributes;
    let unit = attrs.source_unit();
    let max = if attrs.source_range.value == "AUTO" {
        attrs
            .source_range
            .range
            .iter()
            .filter_map(|r| parse_to_decimal(r, None))
            .fold(None, |acc: Option<f64>, v| {
                Some(acc.map_or(v, |a| a.max(v)))
            })
    } else {
        parse_to_decimal(&attrs.source_range.value, Some(unit))
    };
    let (y_min, y_max) = match max {
        Some(m) if m.is_finite() => (compute_min_range(-m, m), compute_max_range(-m, m)),
        _ => (0.0, 2.0),
    };
    Trace {
        x: axis.data.clone(),
        y: vec![channel.bias.value; axis.data.len()],
        y_min,
        y_max,
    }
}

fn linear_values(start: f64, stop: f64, count: usize) -> Vec<f64> {
    if count <= 1 {
        return vec![start; count];
    }
    let increment = (stop - start) / (count - 1) as f64;
    (0..count).map(|i| start + i as f64 * increment).collect()
}

fn log_values(start: f64, stop: f64, count: usize) -> Vec<f64> {
    let start = if start > 0.0 { start } else { 1e-12 };
    let stop = if stop > 0.0 { stop } else { 1e-12 };
    if count <= 1 {
        return vec![start; count];
    }
    let factor = (stop / start).powf(1.0 / (count - 1) as f64);
    (0..count).map(|i| start * factor.powf(i as f64)).collect()
}

/// Step trace: one level per step across the shared axis.
#[must_use]
pub fn step_trace(channel: &StepChannel, config: &SweepConfig, axis: &XAxis) -> Trace {
    let ssc = &channel.start_stop_channel;
    let list_step = config.step_global_parameters.list_step;
    let num_steps = config
        .step_global_parameters
        .step_points
        .value
        .clamp(2, MAX_POINT_COUNT) as usize;
    let n = axis.data.len();

    let (y, y_min, y_max) = if list_step {
        let mut values = list_values(&ssc.list);
        let (lo, hi) = range_of(&values);
        let pad = values.last().copied().unwrap_or(0.0);
        values.resize(n, pad);
        (values, lo, hi)
    } else if ssc.style.value == "LOG" {
        let values = log_values(ssc.start.value, ssc.stop.value, n);
        let (lo, hi) = (
            compute_min_range(ssc.start.value, ssc.stop.value),
            compute_max_range(ssc.start.value, ssc.stop.value),
        );
        (values, lo, hi)
    } else {
        let step_width = n / num_steps;
        let mut values = Vec::with_capacity(n);
        for level in linear_values(ssc.start.value, ssc.stop.value, num_steps) {
            values.extend(std::iter::repeat_n(level, step_width));
        }
        values.push(ssc.stop.value);
        let (lo, hi) = (
            compute_min_range(ssc.start.value, ssc.stop.value),
            compute_max_range(ssc.start.value, ssc.stop.value),
        );
        (values, lo, hi)
    };

    Trace {
        x: axis.data.clone(),
        y,
        y_min,
        y_max,
    }
}

/// Sweep trace: the sweep values repeated inside every step interval.
#[must_use]
pub fn sweep_trace(channel: &SweepChannel, config: &SweepConfig, axis: &XAxis) -> Trace {
    let ssc = &channel.start_stop_channel;
    let list_sweep = config.sweep_global_parameters.list_sweep;
    let num_points = config
        .sweep_global_parameters
        .sweep_points
        .value
        .clamp(2, MAX_POINT_COUNT) as usize;
    let num_steps = config
        .step_global_parameters
        .step_points
        .value
        .clamp(minimum_step_points(config), MAX_POINT_COUNT) as usize;
    let delay = config.step_global_parameters.step_to_sweep_delay.value;

    let (mut values, y_min, y_max) = if list_sweep {
        let values = list_values(&ssc.list);
        let (lo, hi) = range_of(&values);
        (values, lo, hi)
    } else {
        let values = if ssc.style.value == "LOG" {
            log_values(ssc.start.value, ssc.stop.value, num_points)
        } else {
            linear_values(ssc.start.value, ssc.stop.value, num_points)
        };
        (
            values,
            compute_min_range(ssc.start.value, ssc.stop.value),
            compute_max_range(ssc.start.value, ssc.stop.value),
        )
    };

    let has_delay = delay > 0.0 && axis.total_time_per_step > 0.0;
    if has_delay {
        values.insert(0, 0.0);
    }

    let mut x = Vec::new();
    if axis.data.len() > 1 {
        for w in axis.data.windows(2) {
            let (step_start, step_end) = (w[0], w[1]);
            if has_delay {
                x.push(step_start);
                x.push(step_start + delay);
                let sweep_duration = step_end - (step_start + delay);
                for j in 1..num_points {
                    let progress = j as f64 / (num_points - 1).max(1) as f64;
                    x.push(step_start + delay + progress * sweep_duration);
                }
            } else {
                for j in 0..num_points {
                    x.push(step_start + (step_end - step_start) * (j as f64 / num_points as f64));
                }
            }
        }
        x.push(*axis.data.last().unwrap_or(&0.0));
    } else {
        x.clone_from(&axis.data);
    }

    let mut y: Vec<f64> = Vec::with_capacity(num_steps * values.len() + 1);
    for _ in 0..num_steps {
        y.extend_from_slice(&values);
    }
    y.push(values.last().copied().unwrap_or(0.0));

    Trace { x, y, y_min, y_max }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::model::{IpcData, ServerData};

    fn config() -> SweepConfig {
        let ipc: IpcData = serde_json::from_str(include_str!(
            "../../../tests/fixtures/evaluated_response_single_smu.json"
        ))
        .unwrap();
        let data: ServerData = serde_json::from_str(&ipc.json_value).unwrap();
        data.sweep_model.sweep_config
    }

    fn axis(steps: usize) -> XAxis {
        XAxis {
            data: (0..=steps).map(|i| i as f64 * 3.0).collect(),
            tick_difference: steps as f64 * 0.3,
            total_time_per_step: 3.0,
        }
    }

    #[test]
    fn linear_and_log_values() {
        assert_eq!(linear_values(0.0, 4.0, 5), vec![0.0, 1.0, 2.0, 3.0, 4.0]);
        let log = log_values(1.0, 100.0, 3);
        assert!((log[1] - 10.0).abs() < 1e-9);
        assert_eq!(linear_values(1.0, 2.0, 1), vec![1.0]);
    }

    #[test]
    fn range_pads() {
        let (lo, hi) = range_of(&[1.0, 3.0]);
        assert!((lo - 0.8).abs() < 1e-12);
        assert!((hi - 3.2).abs() < 1e-12);
    }

    #[test]
    fn plot_allocations_are_capped_at_backend_point_limit() {
        let mut config = config();
        config.step_global_parameters.step_points.value = i32::MAX;
        config.sweep_global_parameters.sweep_points.value = 10;

        let x_axis = compute_x_axis(&config);
        assert_eq!(x_axis.data.len(), MAX_POINT_COUNT as usize + 1);
        let step = step_trace(
            &config.step_channels[0],
            &config,
            &axis(MAX_POINT_COUNT as usize),
        );
        assert_eq!(step.y.len(), MAX_POINT_COUNT as usize + 1);

        config.step_global_parameters.step_points.value = 2;
        config.sweep_global_parameters.sweep_points.value = i32::MAX;
        let sweep = sweep_trace(&config.sweep_channels[0], &config, &axis(2));
        assert_eq!(sweep.y.len(), 2 * MAX_POINT_COUNT as usize + 1);
    }
}
