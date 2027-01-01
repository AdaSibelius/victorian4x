//! Work that falls into independent pieces, shared among the cores of the machine.

use std::num::NonZero;
use std::panic::resume_unwind;
use std::sync::{Mutex, PoisonError};
use std::thread;

/// Items that a thread takes at a time. Fewer than this are not worth a second thread, and that
/// is all there is on the shipped map.
const PORTION: usize = 5_000;

/// What `work` makes of each portion of the items, in their order. The threads end before this
/// returns, and one core stays free for the UI.
pub(crate) fn map<T: Sync, R: Send>(items: &[T], work: impl Fn(&[T]) -> R + Sync) -> Vec<R> {
    let portions = items.chunks(PORTION);
    let cores = thread::available_parallelism().map_or(1, NonZero::get);
    let threads = portions.len().min(cores.saturating_sub(1));
    if threads <= 1 {
        return portions.map(work).collect();
    }
    let waiting = Mutex::new(portions.enumerate());
    let take = || {
        let mut waiting = waiting.lock().unwrap_or_else(PoisonError::into_inner);
        waiting.next()
    };
    let serve = || {
        let mut done = Vec::new();
        while let Some((place, portion)) = take() {
            done.push((place, work(portion)));
        }
        done
    };
    let mut done = thread::scope(|scope| {
        let helpers: Vec<_> = (1..threads).map(|_| scope.spawn(serve)).collect();
        let mut done = serve();
        for helper in helpers {
            done.extend(helper.join().unwrap_or_else(|panic| resume_unwind(panic)));
        }
        done
    });
    done.sort_unstable_by_key(|(place, _)| *place);
    done.into_iter().map(|(_, result)| result).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn results_keep_the_order_of_the_items_however_many_there_are() {
        for count in [0, 1, PORTION, PORTION + 1, 7 * PORTION + 3] {
            let items: Vec<usize> = (0..count).collect();
            let double = |items: &[usize]| items.iter().map(|item| 2 * item).collect::<Vec<_>>();
            let doubled = map(&items, double).concat();
            assert_eq!(doubled.len(), count);
            let right = |(place, result)| 2 * place == result;
            assert!(doubled.into_iter().enumerate().all(right), "{count} items");
        }
    }
}
