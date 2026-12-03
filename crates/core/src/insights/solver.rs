//! The level model: an Elo-style MAP estimate over first attempts.

/// Weight halves every this many days.
pub const HALF_LIFE_DAYS: f64 = 180.0;
/// Prior spread for a topic, in rating points.
pub const TOPIC_SIGMA: f64 = 200.0;
/// Prior spread for the overall level.
pub const OVERALL_SIGMA: f64 = 400.0;
/// Prior centre for the overall level.
pub const OVERALL_CENTRE: f64 = 1200.0;

const C: f64 = std::f64::consts::LN_10 / 400.0;
const LOW: f64 = 0.0;
const HIGH: f64 = 4000.0;
const ITERATIONS: u32 = 60;

/// One first attempt.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Point {
    pub rating: f64,
    /// 1 clean, 0.5 struggled, 0 failed.
    pub score: f64,
    pub age_days: f64,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Estimate {
    pub level: f64,
    pub se: f64,
    /// Sum of the recency weights.
    pub n_eff: f64,
}

/// Chance of solving a problem rated `rating` at level `level`.
pub fn p(level: f64, rating: f64) -> f64 {
    1.0 / (1.0 + 10f64.powf((rating - level) / 400.0))
}

fn weight(point: &Point) -> f64 {
    0.5f64.powf(point.age_days.max(0.0) / HALF_LIFE_DAYS)
}

/// Derivative of the log posterior; decreases in `t`.
fn slope(points: &[Point], t: f64, centre: f64, sigma: f64) -> f64 {
    let data: f64 = points
        .iter()
        .map(|pt| weight(pt) * (pt.score - p(t, pt.rating)))
        .sum();
    C * data - (t - centre) / (sigma * sigma)
}

/// The level that best explains `points`, pulled toward `centre` by a prior
/// of spread `sigma`.
pub fn solve(points: &[Point], centre: f64, sigma: f64) -> Estimate {
    let (mut low, mut high) = (LOW, HIGH);
    for _ in 0..ITERATIONS {
        let mid = (low + high) / 2.0;
        if slope(points, mid, centre, sigma) > 0.0 {
            low = mid;
        } else {
            high = mid;
        }
    }
    let level = (low + high) / 2.0;
    let information: f64 = points
        .iter()
        .map(|pt| {
            let q = p(level, pt.rating);
            weight(pt) * q * (1.0 - q)
        })
        .sum();
    Estimate {
        level,
        se: 1.0 / (C * C * information + 1.0 / (sigma * sigma)).sqrt(),
        n_eff: points.iter().map(weight).sum(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn pts(n: usize, rating: f64, score: f64, age_days: f64) -> Vec<Point> {
        vec![
            Point {
                rating,
                score,
                age_days
            };
            n
        ]
    }

    #[test]
    fn an_even_match_is_a_coin_flip() {
        assert!((p(1500.0, 1500.0) - 0.5).abs() < 1e-12);
        assert!(p(1500.0, 1100.0) > 0.5);
        assert!(p(1500.0, 1900.0) < 0.5);
    }

    #[test]
    fn no_data_gives_the_centre() {
        let e = solve(&[], 1337.0, TOPIC_SIGMA);
        assert!((e.level - 1337.0).abs() < 1e-6);
        assert_eq!(e.n_eff, 0.0);
        assert!((e.se - TOPIC_SIGMA).abs() < 1e-6);
    }

    #[test]
    fn solves_above_the_centre_and_fails_below_it() {
        assert!(solve(&pts(5, 1500.0, 1.0, 0.0), 1200.0, TOPIC_SIGMA).level > 1200.0);
        assert!(solve(&pts(5, 1000.0, 0.0, 0.0), 1200.0, TOPIC_SIGMA).level < 1200.0);
    }

    #[test]
    fn less_data_stays_closer_to_the_centre() {
        let few = solve(&pts(2, 1800.0, 1.0, 0.0), 1200.0, TOPIC_SIGMA).level;
        let many = solve(&pts(20, 1800.0, 1.0, 0.0), 1200.0, TOPIC_SIGMA).level;
        assert!(few > 1200.0);
        assert!(few < many);
    }

    #[test]
    fn weight_halves_at_180_days() {
        let w = |age_days| {
            weight(&Point {
                rating: 0.0,
                score: 0.0,
                age_days,
            })
        };
        assert!((w(0.0) - 1.0).abs() < 1e-12);
        assert!((w(180.0) - 0.5).abs() < 1e-12);
        assert!((w(360.0) - 0.25).abs() < 1e-12);
    }

    #[test]
    fn old_attempts_pull_less() {
        let fresh = solve(&pts(5, 1800.0, 1.0, 0.0), 1200.0, TOPIC_SIGMA).level;
        let old = solve(&pts(5, 1800.0, 1.0, 360.0), 1200.0, TOPIC_SIGMA).level;
        assert!(old < fresh);
    }

    #[test]
    fn the_root_is_found_within_one_point() {
        let mut points = pts(4, 1400.0, 1.0, 10.0);
        points.extend(pts(3, 1700.0, 0.0, 50.0));
        points.extend(pts(2, 1500.0, 0.5, 100.0));
        let level = solve(&points, 1200.0, TOPIC_SIGMA).level;
        assert!(slope(&points, level - 1.0, 1200.0, TOPIC_SIGMA) > 0.0);
        assert!(slope(&points, level + 1.0, 1200.0, TOPIC_SIGMA) < 0.0);
    }

    #[test]
    fn uncertainty_shrinks_as_data_grows() {
        let se = |n| solve(&pts(n, 1200.0, 0.5, 0.0), 1200.0, TOPIC_SIGMA).se;
        assert!(se(1) > se(5));
        assert!(se(5) > se(50));
    }
}
