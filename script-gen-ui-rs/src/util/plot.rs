//! Helpers shared by the preview plots, ported from `plot-utils.ts`.

#[must_use]
pub fn compute_max_range(start: f64, stop: f64) -> f64 {
    start.max(stop) + (stop - start).abs() * 0.1
}

#[must_use]
pub fn compute_min_range(start: f64, stop: f64) -> f64 {
    start.min(stop) - (stop - start).abs() * 0.1
}

/// Reduces `data` to roughly `target_len` bins, keeping the min and max of each
/// bin so peaks are preserved.
#[must_use]
pub fn min_max_downsample(data: &[f64], target_len: usize) -> Vec<f64> {
    let n = data.len();
    if target_len == 0 || target_len >= n {
        return data.to_vec();
    }
    let bin_size = n as f64 / target_len as f64;
    let mut out = Vec::with_capacity(target_len * 2);
    for i in 0..target_len {
        let start = (i as f64 * bin_size).floor() as usize;
        let end = (((i + 1) as f64 * bin_size).floor() as usize).min(n);
        let bin = &data[start..end];
        if !bin.is_empty() {
            let min = bin.iter().copied().fold(f64::INFINITY, f64::min);
            let max = bin.iter().copied().fold(f64::NEG_INFINITY, f64::max);
            out.push(min);
            out.push(max);
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ranges_pad_by_ten_percent() {
        assert!((compute_max_range(0.0, 10.0) - 11.0).abs() < 1e-12);
        assert!((compute_min_range(0.0, 10.0) + 1.0).abs() < 1e-12);
        assert!((compute_min_range(10.0, 0.0) + 1.0).abs() < 1e-12);
    }

    #[test]
    fn downsample_keeps_extremes() {
        let data: Vec<f64> = (0..100).map(f64::from).collect();
        let out = min_max_downsample(&data, 10);
        assert_eq!(out.len(), 20);
        assert_eq!(out[0], 0.0);
        assert_eq!(out[19], 99.0);
        assert_eq!(min_max_downsample(&data, 200), data);
    }
}
