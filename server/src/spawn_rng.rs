use crate::spawn::RandomSource;

pub const UCRT_RAND_MULTIPLIER: u32 = 0x343fd;
pub const UCRT_RAND_INCREMENT: u32 = 0x269ec3;
pub const UCRT_RAND_OUTPUT_MASK: u32 = 0x7fff;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct UcrtRandom {
    state: u32,
}

impl UcrtRandom {
    pub const fn from_seed(seed: u32) -> Self {
        Self::from_state(seed)
    }

    pub const fn from_state(state: u32) -> Self {
        Self { state }
    }

    pub const fn state(&self) -> u32 {
        self.state
    }

    pub fn reseed(&mut self, seed: u32) {
        self.state = seed;
    }

    pub fn next_value(&mut self) -> u32 {
        self.state = self
            .state
            .wrapping_mul(UCRT_RAND_MULTIPLIER)
            .wrapping_add(UCRT_RAND_INCREMENT);
        (self.state >> 16) & UCRT_RAND_OUTPUT_MASK
    }

    pub fn skip(&mut self, count: usize) {
        for _ in 0..count {
            self.next_value();
        }
    }
}

impl RandomSource for UcrtRandom {
    fn next_rand(&mut self) -> u32 {
        self.next_value()
    }
}
