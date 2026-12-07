//! The deterministic random source: the same key always gives the same sequence, so a seed is
//! a permanent address for its creature.
//!
//! The sequence is the one every release has given: a 128-bit PCG generator with the DXSM
//! output (the one Go's math/rand/v2 has, which the Go server used), seeded from SHA-256 of
//! the key, and the same reductions to floats and ranges. Changing any of it changes every
//! creature, which is a new generator version.

use sha2::{Digest, Sha256};

pub(crate) struct Rng {
    state: u128,
}

const MUL: u128 = (2549297995355413924u128 << 64) | 4865540595714422341u128;
const INC: u128 = (6364136223846793005u128 << 64) | 1442695040888963407u128;

impl Rng {
    pub fn new(parts: &[&str]) -> Rng {
        let mut h = Sha256::new();
        for p in parts {
            h.update(p.as_bytes());
            h.update([0u8]);
        }
        let sum = h.finalize();
        let hi = u64::from_le_bytes(sum[..8].try_into().unwrap());
        let lo = u64::from_le_bytes(sum[8..16].try_into().unwrap());
        Rng {
            state: (u128::from(hi) << 64) | u128::from(lo),
        }
    }

    fn uint64(&mut self) -> u64 {
        self.state = self.state.wrapping_mul(MUL).wrapping_add(INC);
        let (mut hi, lo) = ((self.state >> 64) as u64, self.state as u64);
        hi ^= hi >> 32;
        hi = hi.wrapping_mul(0xda942042e4dd58b5);
        hi ^= hi >> 48;
        hi.wrapping_mul(lo | 1)
    }

    /// A value in [0, 1).
    fn float64(&mut self) -> f64 {
        (self.uint64() << 11 >> 11) as f64 / (1u64 << 53) as f64
    }

    /// A value in [0, n), without bias.
    fn below(&mut self, n: u64) -> u64 {
        if n & (n - 1) == 0 {
            return self.uint64() & (n - 1);
        }
        let mut m = u128::from(self.uint64()) * u128::from(n);
        if (m as u64) < n {
            let thresh = n.wrapping_neg() % n;
            while (m as u64) < thresh {
                m = u128::from(self.uint64()) * u128::from(n);
            }
        }
        (m >> 64) as u64
    }

    /// A value in [lo, hi).
    pub fn float(&mut self, lo: f64, hi: f64) -> f64 {
        lo + self.float64() * (hi - lo)
    }

    /// A value in [lo, hi].
    pub fn intn(&mut self, lo: i64, hi: i64) -> i64 {
        lo + self.below((hi - lo + 1) as u64) as i64
    }

    pub fn chance(&mut self, p: f64) -> bool {
        self.float64() < p
    }

    pub fn pick<'a, T>(&mut self, items: &'a [T]) -> &'a T {
        &items[self.below(items.len() as u64) as usize]
    }

    /// An index picked with probability proportional to its weight.
    pub fn weighted(&mut self, weights: &[f64]) -> usize {
        let total: f64 = weights.iter().fold(0.0, |a, w| a + w);
        let mut x = self.float64() * total;
        for (i, w) in weights.iter().enumerate() {
            if x < *w {
                return i;
            }
            x -= w;
        }
        weights.len() - 1
    }
}

pub(crate) fn clamp(v: f64, lo: f64, hi: f64) -> f64 {
    lo.max(hi.min(v))
}
