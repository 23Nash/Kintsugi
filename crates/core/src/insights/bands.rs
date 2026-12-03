//! Rating bands: how the owner does at each 200-point slice of difficulty.

use std::collections::BTreeMap;

use serde::Serialize;

/// Band width in rating points.
pub const BAND_WIDTH: i64 = 200;
/// Lowest band start; ratings under it fall into it.
const BAND_FLOOR: i64 = 800;
/// z for a 95% interval.
const Z: f64 = 1.96;
/// A band is comfortable when its lower bound reaches this.
const CEILING_BOUND: f64 = 0.5;

#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Band {
    /// First rating in the band, e.g. 1000 for 1000-1199.
    pub low: i64,
    /// Last rating in the band.
    pub high: i64,
    /// First attempts in the band.
    pub n: usize,
    /// Of those, solved cleanly.
    pub clean: usize,
    pub clean_rate: f64,
    /// 95% Wilson lower bound of the clean rate.
    pub lower_bound: f64,
}

/// Lower end of the 95% Wilson score interval for `clean` successes in `n`.
pub fn wilson_lower(clean: usize, n: usize) -> f64 {
    if n == 0 {
        return 0.0;
    }
    let n = n as f64;
    let p = clean as f64 / n;
    let z2 = Z * Z;
    let centre = p + z2 / (2.0 * n);
    let spread = Z * (p * (1.0 - p) / n + z2 / (4.0 * n * n)).sqrt();
    ((centre - spread) / (1.0 + z2 / n)).max(0.0)
}

/// The band start for a rating.
pub fn band_low(rating: i64) -> i64 {
    BAND_FLOOR.max(rating.div_euclid(BAND_WIDTH) * BAND_WIDTH)
}

/// Bands with at least one attempt, lowest first. Each item is a first
/// attempt's `(rating, solved cleanly)`.
pub fn bands(attempts: &[(i64, bool)]) -> Vec<Band> {
    let mut grouped: BTreeMap<i64, (usize, usize)> = BTreeMap::new();
    for &(rating, clean) in attempts {
        let entry = grouped.entry(band_low(rating)).or_default();
        entry.0 += 1;
        entry.1 += usize::from(clean);
    }
    grouped
        .into_iter()
        .map(|(low, (n, clean))| Band {
            low,
            high: low + BAND_WIDTH - 1,
            n,
            clean,
            clean_rate: clean as f64 / n as f64,
            lower_bound: wilson_lower(clean, n),
        })
        .collect()
}

/// Start of the highest band whose lower bound is at least 0.5, if any.
pub fn comfort_ceiling(bands: &[Band]) -> Option<i64> {
    bands
        .iter()
        .filter(|b| b.lower_bound >= CEILING_BOUND)
        .map(|b| b.low)
        .max()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn wilson_of_nothing_is_zero() {
        assert_eq!(wilson_lower(0, 0), 0.0);
    }

    #[test]
    fn wilson_of_five_for_five() {
        // z2 = 3.8416. (1 + 3.8416/10 - 1.96*sqrt(3.8416/100)) / (1 + 3.8416/5)
        // = (1.38416 - 0.38416) / 1.76832 = 0.56552...
        let got = wilson_lower(5, 5);
        assert!((got - 0.5655).abs() < 1e-3, "{got}");
    }

    #[test]
    fn wilson_of_zero_for_five_is_zero() {
        assert!(wilson_lower(0, 5) < 1e-9);
    }

    #[test]
    fn bands_are_200_wide_from_800() {
        assert_eq!(band_low(800), 800);
        assert_eq!(band_low(999), 800);
        assert_eq!(band_low(1000), 1000);
        assert_eq!(band_low(1399), 1200);
        assert_eq!(band_low(600), 800);
    }

    #[test]
    fn ceiling_is_highest_band_above_half() {
        let all = bands(&[
            (800, true),
            (800, true),
            (800, true),
            (800, true),
            (800, true),
            (1000, true),
            (1000, true),
            (1000, true),
            (1000, true),
            (1000, true),
            (1400, true),
        ]);
        // 1400 has one attempt: lower bound 0.21, below 0.5.
        assert_eq!(comfort_ceiling(&all), Some(1000));
        assert_eq!(comfort_ceiling(&[]), None);
    }
}
