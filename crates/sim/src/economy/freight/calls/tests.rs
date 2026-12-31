use std::cmp::Ordering;
use std::collections::BinaryHeap;

use super::*;

#[derive(Clone, Copy)]
struct ExpectedCall(Call);

impl PartialEq for ExpectedCall {
    fn eq(&self, other: &Self) -> bool {
        self.cmp(other).is_eq()
    }
}

impl Eq for ExpectedCall {}

impl PartialOrd for ExpectedCall {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

impl Ord for ExpectedCall {
    fn cmp(&self, other: &Self) -> Ordering {
        other
            .0
            .waits
            .cmp(&self.0.waits)
            .then_with(|| self.0.profit.total_cmp(&other.0.profit))
            .then_with(|| other.0.good.cmp(&self.0.good))
            .then_with(|| other.0.market.cmp(&self.0.market))
    }
}

#[test]
fn call_queue_round_trips_profit_and_matches_waits_profit_id_order() {
    let mut queue = CallQueue::new(6);
    let samples = [
        (true, 10.0, 0, 1),
        (false, 5.0, 2, 3),
        (false, 5.0, 1, 9),
        (false, 5.0, 1, 2),
        (false, 12.25, 4, 0),
        (false, 0.0, 0, 0),
        (true, -0.5, 0, 0),
    ];
    for (waits, profit, good, market) in samples {
        queue.push(Call {
            waits,
            profit,
            good: GoodId(good),
            market: Place(market),
        });
    }
    let popped: Vec<_> = std::iter::from_fn(|| queue.pop()).collect();
    let order: Vec<_> = popped
        .iter()
        .map(|c| (c.waits, c.profit.to_bits(), c.good, c.market))
        .collect();
    assert_eq!(
        order,
        [
            (false, 12.25f64.to_bits(), GoodId(4), Place(0)),
            (false, 5.0f64.to_bits(), GoodId(1), Place(2)),
            (false, 5.0f64.to_bits(), GoodId(1), Place(9)),
            (false, 5.0f64.to_bits(), GoodId(2), Place(3)),
            (false, 0.0f64.to_bits(), GoodId(0), Place(0)),
            (true, 10.0f64.to_bits(), GoodId(0), Place(1)),
            (true, (-0.5f64).to_bits(), GoodId(0), Place(0)),
        ]
    );
}

#[test]
fn call_queue_matches_binary_heap_across_init_interleaved_pushes_and_ties() {
    let goods = 12usize;
    let mut queue = CallQueue::new(goods);
    let mut ref_heap = BinaryHeap::new();
    let mut seed = 0x1234_5678_9abc_def0u64;
    let mut next = || {
        seed = seed.wrapping_mul(6364136223846793005).wrapping_add(1);
        seed
    };
    let profits = [-2.0, -0.0, 0.0, 1.5, 1.5, 3.25, 7.0, 12.0];
    for _ in 0..80 {
        let call = Call {
            waits: false,
            profit: profits[(next() as usize) % profits.len()],
            good: GoodId(((next() as usize) % goods) as u16),
            market: Place((next() as u32) % 40),
        };
        queue.push_initial(call);
        ref_heap.push(ExpectedCall(call));
    }
    queue.finish_init();
    for step in 0..160 {
        if step % 3 != 0 {
            let call = Call {
                waits: (next() & 3) == 0,
                profit: profits[(next() as usize) % profits.len()],
                good: GoodId(((next() as usize) % goods) as u16),
                market: Place((next() as u32) % 40),
            };
            queue.push(call);
            ref_heap.push(ExpectedCall(call));
        }
        if step % 2 == 0 {
            let actual = queue.pop();
            let expected = ref_heap.pop().map(|ExpectedCall(c)| c);
            assert_eq!(
                actual.map(|c| (c.waits, c.profit.to_bits(), c.good, c.market)),
                expected.map(|c| (c.waits, c.profit.to_bits(), c.good, c.market))
            );
        }
    }
    while let Some(ExpectedCall(expected)) = ref_heap.pop() {
        let actual = queue.pop().expect("same length");
        assert_eq!(
            (
                actual.waits,
                actual.profit.to_bits(),
                actual.good,
                actual.market
            ),
            (
                expected.waits,
                expected.profit.to_bits(),
                expected.good,
                expected.market
            )
        );
    }
    assert!(queue.pop().is_none());
}
