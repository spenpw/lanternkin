//! Chance. Every random thing in the game comes from one of these, so the same seed plays the same game.

#[derive(Clone)]
pub struct Rng(pub u64);

impl Rng {
    pub fn next(&mut self) -> u32 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        (self.0.wrapping_mul(0x2545F4914F6CDD1D) >> 32) as u32
    }

    pub fn below(&mut self, n: u32) -> u32 {
        if n == 0 {
            0
        } else {
            self.next() % n
        }
    }

    pub fn pct(&mut self, p: u32) -> bool {
        self.below(100) < p
    }

    /// One of these, each as likely as its weight says.
    pub fn weighted<T: Copy>(&mut self, choices: &[(T, u32)]) -> T {
        let mut left = self.below(choices.iter().map(|choice| choice.1).sum());
        for &(what, weight) in choices {
            if left < weight {
                return what;
            }
            left -= weight;
        }
        panic!("nothing to choose from")
    }
}
