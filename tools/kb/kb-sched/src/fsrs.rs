//! FSRS-5, the forward step only, with its published default parameters.
//! A card's memory is its stability S (days until recall falls to 90%) and
//! difficulty D (1 to 10); each review updates both from the rating:
//! 1 Again, 2 Hard, 3 Good, 4 Easy.

/// FSRS-5 default parameters w0..w18.
pub const W: [f64; 19] = [
    0.40255, 1.18385, 3.173, 15.69105, 7.1949, 0.5345, 1.4604, 0.0046, 1.54575, 0.1192, 1.01925, 1.9395, 0.11, 0.29605, 2.2698, 0.2315,
    2.9898, 0.51655, 0.6621,
];
const DECAY: f64 = -0.5;
const FACTOR: f64 = 19.0 / 81.0;
pub const MAX_INTERVAL: i64 = 36_500;

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Memory {
    pub stability: f64,
    pub difficulty: f64,
}

/// Probability of recall after `days` days with stability `stability`.
pub fn retrievability(days: f64, stability: f64) -> f64 {
    (1.0 + FACTOR * days.max(0.0) / stability).powf(DECAY)
}

/// Days until recall falls to `retention`, at least 1.
pub fn interval(stability: f64, retention: f64) -> i64 {
    let days = stability / FACTOR * (retention.powf(1.0 / DECAY) - 1.0);
    (days.round() as i64).clamp(1, MAX_INTERVAL)
}

fn initial_difficulty(rating: u8) -> f64 {
    W[4] - (W[5] * (f64::from(rating) - 1.0)).exp() + 1.0
}

/// Memory after the first review.
pub fn first(rating: u8) -> Memory {
    Memory { stability: W[usize::from(rating) - 1], difficulty: initial_difficulty(rating).clamp(1.0, 10.0) }
}

/// Memory after a review `days` days after the last one.
pub fn next(memory: Memory, days: i64, rating: u8) -> Memory {
    let Memory { stability: s, difficulty: d } = memory;
    let g = f64::from(rating);
    let stability = if days <= 0 {
        // Again on the same day: short-term stability.
        s * (W[17] * (g - 3.0 + W[18])).exp()
    } else {
        let r = retrievability(days as f64, s);
        if rating == 1 {
            let forgot = W[11] * d.powf(-W[12]) * ((s + 1.0).powf(W[13]) - 1.0) * (W[14] * (1.0 - r)).exp();
            forgot.min(s)
        } else {
            let hard = if rating == 2 { W[15] } else { 1.0 };
            let easy = if rating == 4 { W[16] } else { 1.0 };
            s * (W[8].exp() * (11.0 - d) * s.powf(-W[9]) * ((W[10] * (1.0 - r)).exp() - 1.0) * hard * easy + 1.0)
        }
    };
    let delta = -W[6] * (g - 3.0);
    let damped = d + delta * (10.0 - d) / 9.0;
    let difficulty = (W[7] * initial_difficulty(4) + (1.0 - W[7]) * damped).clamp(1.0, 10.0);
    Memory { stability: stability.clamp(0.01, MAX_INTERVAL as f64), difficulty }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn first_review_uses_the_default_stabilities() {
        assert_eq!(first(1).stability, W[0]);
        assert_eq!(first(3).stability, W[2]);
        assert!((first(3).difficulty - (W[4] - (2.0 * W[5]).exp() + 1.0)).abs() < 1e-12);
        assert!(first(4).difficulty < first(3).difficulty && first(3).difficulty < first(1).difficulty);
    }

    #[test]
    fn retention_and_intervals() {
        assert!((retrievability(10.0, 10.0) - 0.9).abs() < 1e-9, "S is the 90% point");
        assert_eq!(interval(10.0, 0.9), 10);
        assert!(interval(10.0, 0.8) > 10 && interval(10.0, 0.95) < 10);
        assert_eq!(interval(0.1, 0.9), 1, "at least a day");
    }

    #[test]
    fn ratings_order_the_outcome() {
        let start = first(3);
        let after: Vec<Memory> = (1..=4).map(|rating| next(start, 3, rating)).collect();
        assert!(after[0].stability < start.stability, "forgetting lowers stability");
        assert!(after[1].stability < after[2].stability && after[2].stability < after[3].stability);
        assert!(after[1].stability > start.stability, "Hard still grows stability after a gap");
        assert!(after[0].difficulty > after[2].difficulty && after[2].difficulty > after[3].difficulty);
        // Good, three days later: S' = S (e^w8 (11-D) S^-w9 (e^(w10(1-R)) - 1) + 1).
        let r = retrievability(3.0, start.stability);
        let expected = start.stability
            * (W[8].exp() * (11.0 - start.difficulty) * start.stability.powf(-W[9]) * ((W[10] * (1.0 - r)).exp() - 1.0) + 1.0);
        assert!((after[2].stability - expected).abs() < 1e-9);
    }

    #[test]
    fn same_day_reviews_change_little() {
        let start = first(3);
        let again = next(start, 0, 1);
        let good = next(start, 0, 3);
        assert!(again.stability < start.stability && good.stability > start.stability);
        assert!(good.stability < start.stability * 1.5);
    }
}
