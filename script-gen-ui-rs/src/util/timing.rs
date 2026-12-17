//! Timing estimation, ported from `timing-calculation.ts`.

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MeasureMode {
    Aperture,
    Nplc,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct TimingInput {
    pub mode: MeasureMode,
    pub num_meas: f64,
    pub overhead: f64,
    pub line_freq: f64,
    /// Aperture time (s) or NPLC count depending on `mode`.
    pub value: f64,
    pub source_delay: f64,
    pub meas_delay: f64,
    pub step_to_sweep_delay: f64,
    pub sweep_points: f64,
}

/// Time spent measuring a single sweep point.
#[must_use]
pub fn measure_time(input: &TimingInput) -> f64 {
    match input.mode {
        MeasureMode::Aperture => {
            input.num_meas * (input.value + input.meas_delay) + input.source_delay
        }
        MeasureMode::Nplc => {
            input.num_meas * ((1.0 / input.line_freq) * input.value)
                + input.meas_delay
                + input.source_delay
        }
    }
}

/// Total time for one step: the step-to-sweep delay plus every sweep point.
#[must_use]
pub fn total_time(input: &TimingInput) -> f64 {
    input.step_to_sweep_delay + input.sweep_points * (input.overhead + measure_time(input))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn nplc_total() {
        let input = TimingInput {
            mode: MeasureMode::Nplc,
            num_meas: 1.0,
            overhead: 0.0,
            line_freq: 50.0,
            value: 1.0,
            source_delay: 0.0,
            meas_delay: 0.0,
            step_to_sweep_delay: 0.0,
            sweep_points: 10.0,
        };
        assert!((total_time(&input) - 0.2).abs() < 1e-12);
    }
}
