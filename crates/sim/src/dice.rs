//! Draws from the one seeded generator of a campaign, which is part of its state: a save and a replay
//! go on with the same draws.

use rand_chacha::rand_core::Rng;
use rand_chacha::ChaCha8Rng;

/// From 0 up to but excluding 1, in steps of 2^-53: the precision of an f64.
pub(crate) fn uniform(rng: &mut ChaCha8Rng) -> f64 {
    const STEPS: f64 = (1_u64 << 53) as f64;
    (rng.next_u64() >> 11) as f64 / STEPS
}

/// Whether something happens that does so once in `turns` on average. Always, if that is 1.
pub(crate) fn once_in(rng: &mut ChaCha8Rng, turns: u32) -> bool {
    uniform(rng) * f64::from(turns) < 1.0
}

#[cfg(test)]
mod tests {
    use rand_chacha::rand_core::SeedableRng;

    use super::*;

    #[test]
    fn what_happens_once_in_six_turns_does_so_in_a_sixth_of_them() {
        for seed in 0..20 {
            let mut rng = ChaCha8Rng::seed_from_u64(seed);
            assert!((0..100).all(|_| once_in(&mut rng, 1)), "seed {seed}");
            let times = (0..6_000).filter(|_| once_in(&mut rng, 6)).count();
            // The standard deviation of 6,000 such draws is 29.
            assert!((850..=1_150).contains(&times), "seed {seed}: {times}");
        }
    }
}
