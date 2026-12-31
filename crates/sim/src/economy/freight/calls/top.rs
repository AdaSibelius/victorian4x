//! Indexed 4-ary min-heap across unique good indices, plus shared 4-child minimum selection.

pub(super) const ARITY: usize = 4;
const ABSENT: u16 = u16::MAX;

/// Indexed 4-ary min-heap ordered by `(key, good)` ascending across unique good indices.
pub(super) struct TopHeap {
    pub(super) keys: Vec<u64>,
    pub(super) goods: Vec<u16>,
    pos: Vec<u16>,
}

impl TopHeap {
    pub(super) fn new(goods: usize) -> Self {
        debug_assert!(goods <= usize::from(ABSENT));
        Self {
            keys: Vec::new(),
            goods: Vec::new(),
            pos: vec![ABSENT; goods],
        }
    }

    pub(super) fn upsert(&mut self, good: u16, key: u64) {
        let slot = self.pos[usize::from(good)];
        if slot == ABSENT {
            let idx = self.keys.len();
            self.keys.push(key);
            self.goods.push(good);
            self.pos[usize::from(good)] = idx as u16;
            self.sift_up(idx);
        } else {
            let idx = usize::from(slot);
            debug_assert!(key <= self.keys[idx]);
            self.keys[idx] = key;
            self.sift_up(idx);
        }
    }

    pub(super) fn replace_root(&mut self, key: u64) {
        self.keys[0] = key;
        self.sift_down(0);
    }

    pub(super) fn pop_root(&mut self) {
        let removed = self.goods[0];
        self.pos[usize::from(removed)] = ABSENT;
        let last_k = self.keys.pop().expect("non-empty");
        let last_g = self.goods.pop().expect("non-empty");
        if !self.keys.is_empty() {
            self.keys[0] = last_k;
            self.goods[0] = last_g;
            self.pos[usize::from(last_g)] = 0;
            self.sift_down(0);
        }
    }

    fn sift_up(&mut self, mut idx: usize) {
        let (key, good) = (self.keys[idx], self.goods[idx]);
        while idx > 0 {
            let p = (idx - 1) / ARITY;
            let pk = self.keys[p];
            if key > pk || (key == pk && good >= self.goods[p]) {
                break;
            }
            let pg = self.goods[p];
            self.keys[idx] = pk;
            self.goods[idx] = pg;
            self.pos[usize::from(pg)] = idx as u16;
            idx = p;
        }
        self.keys[idx] = key;
        self.goods[idx] = good;
        self.pos[usize::from(good)] = idx as u16;
    }

    fn sift_down(&mut self, mut idx: usize) {
        let (key, good) = (self.keys[idx], self.goods[idx]);
        let len = self.keys.len();
        loop {
            let c = idx * ARITY + 1;
            if c >= len {
                break;
            }
            let (bk, best) = min_child(&self.keys, &self.goods, c, len);
            if bk > key || (bk == key && self.goods[best] >= good) {
                break;
            }
            let bg = self.goods[best];
            self.keys[idx] = bk;
            self.goods[idx] = bg;
            self.pos[usize::from(bg)] = idx as u16;
            idx = best;
        }
        self.keys[idx] = key;
        self.goods[idx] = good;
        self.pos[usize::from(good)] = idx as u16;
    }
}

#[inline(always)]
pub(super) fn min_child<T: Copy + Ord>(
    keys: &[u64],
    ids: &[T],
    c: usize,
    len: usize,
) -> (u64, usize) {
    if c + 3 < len {
        let ks = &keys[c..c + 4];
        let (k0, i0) = if ks[1] < ks[0] || (ks[1] == ks[0] && ids[c + 1] < ids[c]) {
            (ks[1], c + 1)
        } else {
            (ks[0], c)
        };
        let (k1, i1) = if ks[3] < ks[2] || (ks[3] == ks[2] && ids[c + 3] < ids[c + 2]) {
            (ks[3], c + 3)
        } else {
            (ks[2], c + 2)
        };
        if k1 < k0 || (k1 == k0 && ids[i1] < ids[i0]) {
            (k1, i1)
        } else {
            (k0, i0)
        }
    } else {
        let (mut best, mut bk) = (c, keys[c]);
        for child in (c + 1)..len {
            let ck = keys[child];
            if ck < bk || (ck == bk && ids[child] < ids[best]) {
                (bk, best) = (ck, child);
            }
        }
        (bk, best)
    }
}
