#[derive(Clone)]
pub struct Bits(pub Box<[u64]>);
impl Bits {
    pub fn new(n: usize) -> Self {
        Self(vec![0; n.div_ceil(64).max(2)].into_boxed_slice())
    }
    pub fn toggle(&mut self, i: usize) {
        self.0[i / 64] ^= 1 << (i % 64)
    }
    pub fn has(&self, i: usize) -> bool {
        self.0[i / 64] >> (i % 64) & 1 != 0
    }
    pub fn cells(&self, size: usize) -> impl Iterator<Item = usize> + '_ {
        self.0[..size.div_ceil(64)]
            .iter()
            .enumerate()
            .flat_map(|(index, &mask)| {
                let mut word = mask;
                std::iter::from_fn(move || {
                    if word == 0 {
                        return None;
                    }
                    let cell = index * 64 + word.trailing_zeros() as usize;
                    word &= word - 1;
                    Some(cell)
                })
            })
    }
    pub fn small(&self) -> u128 {
        self.0[0] as u128 | ((self.0[1] as u128) << 64)
    }
}
