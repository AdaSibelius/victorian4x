//! Rolling window of frame times.

use std::collections::VecDeque;

/// About two seconds at 120 Hz.
pub const WINDOW: usize = 240;

#[derive(Default)]
pub struct RollingTimes {
    ms: VecDeque<f32>,
}

impl RollingTimes {
    pub fn push(&mut self, ms: f32) {
        if self.ms.len() == WINDOW {
            self.ms.pop_front();
        }
        self.ms.push_back(ms);
    }

    pub fn clear(&mut self) {
        self.ms.clear();
    }

    /// Oldest first.
    pub fn iter(&self) -> impl Iterator<Item = f32> + '_ {
        self.ms.iter().copied()
    }

    /// Nearest-rank 95th percentile: the smallest sample that at least 95% of samples do not
    /// exceed. `None` without samples.
    pub fn p95(&self) -> Option<f32> {
        let mut sorted: Vec<f32> = self.iter().collect();
        sorted.sort_by(f32::total_cmp);
        let rank = (sorted.len() * 95).div_ceil(100);
        sorted.get(rank.checked_sub(1)?).copied()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn times(ms: impl IntoIterator<Item = f32>) -> RollingTimes {
        let mut times = RollingTimes::default();
        ms.into_iter().for_each(|ms| times.push(ms));
        times
    }

    #[test]
    fn p95_ignores_the_slowest_twentieth_of_frames() {
        // Nearest rank of 20 samples is ceil(19.0) = 19th, so one spike in 20 is tolerated.
        let one_spike = times([50.0].into_iter().chain([2.0; 19]));
        assert_eq!(one_spike.p95(), Some(2.0));
        let two_spikes = times([50.0, 50.0].into_iter().chain([2.0; 18]));
        assert_eq!(two_spikes.p95(), Some(50.0));
    }

    #[test]
    fn p95_of_few_or_no_frames_is_defined() {
        assert_eq!(times([]).p95(), None);
        assert_eq!(times([7.0]).p95(), Some(7.0));
    }

    #[test]
    fn old_frames_leave_the_window() {
        let recovered = times([50.0; WINDOW].into_iter().chain([2.0; WINDOW]));
        assert_eq!(recovered.p95(), Some(2.0));
    }
}
