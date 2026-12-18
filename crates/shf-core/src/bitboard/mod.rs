#[derive(Clone, Copy, Default)]
pub struct Bits(pub [u64; 6]);
impl Bits {
    pub fn toggle(&mut self, i: usize) {
        self.0[i / 64] ^= 1 << (i % 64)
    }
    pub fn has(self, i: usize) -> bool {
        self.0[i / 64] >> (i % 64) & 1 != 0
    }
    pub fn small(self) -> u128 {
        self.0[0] as u128 | ((self.0[1] as u128) << 64)
    }
}
