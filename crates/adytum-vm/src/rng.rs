//! MT19937 random-number state used by `rand`/`randn`/`randi`/`rng`.
//!
//! ADR 0008 records the decision: standard MT19937 with `init_genrand`; the
//! sequence is reproducible across platforms but is not guaranteed to match
//! MATLAB's current generator bit-for-bit (documented in `docs/compat.md`).

/// A standard 32-bit Mersenne Twister.
pub struct Mt19937 {
    state: [u32; 624],
    index: usize,
    /// Seed last passed to [`Mt19937::seed`].
    pub seed: u32,
}

impl Mt19937 {
    /// Creates a generator seeded with `seed`.
    pub fn new(seed: u32) -> Self {
        let mut mt = Self {
            state: [0; 624],
            index: 0,
            seed: 0,
        };
        mt.seed(seed);
        mt
    }

    /// Re-seeds the generator (`init_genrand`).
    pub fn seed(&mut self, seed: u32) {
        self.seed = seed;
        self.state[0] = seed;
        for i in 1..624 {
            let prev = self.state[i - 1];
            self.state[i] = 1_812_433_253u32
                .wrapping_mul(prev ^ (prev >> 30))
                .wrapping_add(i as u32);
        }
        self.index = 624;
    }

    fn twist(&mut self) {
        for i in 0..624 {
            let y = (self.state[i] & 0x8000_0000) | (self.state[(i + 1) % 624] & 0x7fff_ffff);
            let mag = if y & 1 == 0 { 0 } else { 0x9908_b0df };
            self.state[i] = self.state[(i + 397) % 624] ^ (y >> 1) ^ mag;
        }
        self.index = 0;
    }

    /// Next 32-bit output.
    pub fn next_u32(&mut self) -> u32 {
        if self.index >= 624 {
            self.twist();
        }
        let mut y = self.state[self.index];
        y ^= y >> 11;
        y ^= (y << 7) & 0x9d2c_5680;
        y ^= (y << 15) & 0xefc6_0000;
        y ^= y >> 18;
        self.index += 1;
        y
    }

    /// Uniform double in `[0, 1)` built from 53 random bits.
    pub fn uniform(&mut self) -> f64 {
        let a = (self.next_u32() >> 5) as f64;
        let b = (self.next_u32() >> 6) as f64;
        (a * 67_108_864.0 + b) / 9_007_199_254_740_992.0
    }

    /// Standard normal double (Box-Muller with a cached second sample).
    pub fn normal(&mut self, cached: &mut Option<f64>) -> f64 {
        if let Some(z) = cached.take() {
            return z;
        }
        let mut u1 = self.uniform();
        while u1 == 0.0 {
            u1 = self.uniform();
        }
        let u2 = self.uniform();
        let r = (-2.0 * u1.ln()).sqrt();
        let theta = 2.0 * std::f64::consts::PI * u2;
        *cached = Some(r * theta.sin());
        r * theta.cos()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn mt19937_reference_vector() {
        // Reference: first output of MT19937 seeded with 5489 (init_genrand).
        let mut mt = Mt19937::new(5489);
        assert_eq!(mt.next_u32(), 3_499_211_612);
        assert_eq!(mt.next_u32(), 581_869_302);
    }

    #[test]
    fn uniform_range_and_mean() {
        let mut mt = Mt19937::new(42);
        let mut sum = 0.0;
        for _ in 0..10_000 {
            let u = mt.uniform();
            assert!((0.0..1.0).contains(&u));
            sum += u;
        }
        let mean = sum / 10_000.0;
        assert!((mean - 0.5).abs() < 0.02, "mean {mean}");
    }

    #[test]
    fn normal_moments() {
        let mut mt = Mt19937::new(7);
        let mut cached = None;
        let mut sum = 0.0;
        let mut sq = 0.0;
        let n = 20_000;
        for _ in 0..n {
            let z = mt.normal(&mut cached);
            sum += z;
            sq += z * z;
        }
        let mean = sum / n as f64;
        let var = sq / n as f64 - mean * mean;
        assert!(mean.abs() < 0.03, "mean {mean}");
        assert!((var - 1.0).abs() < 0.05, "var {var}");
    }
}
