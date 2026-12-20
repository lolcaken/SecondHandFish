pub const MAX_SIDE: usize = 256;
pub const VERIFIED_SIDE: usize = 32;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Rules {
    pub(crate) w: usize,
    pub(crate) h: usize,
    pub(crate) k: usize,
    pub(crate) ultimate: bool,
}
impl Rules {
    pub fn new(w: usize, h: usize, k: usize) -> Result<Self, String> {
        if !(1..=MAX_SIDE).contains(&w)
            || !(1..=MAX_SIDE).contains(&h)
            || !(2..=w.max(h)).contains(&k)
        {
            return Err("dimensions must be 1..256, K 2..longest side".into());
        }
        Ok(Self {
            w,
            h,
            k,
            ultimate: false,
        })
    }
    pub fn ultimate() -> Self {
        Self {
            w: 9,
            h: 9,
            k: 3,
            ultimate: true,
        }
    }
    pub fn dimensions(self) -> (usize, usize, usize) {
        (self.w, self.h, self.k)
    }
    pub fn classic(self) -> bool {
        self.dimensions() == (3, 3, 3)
    }
    /// Verified center opening from an empty square as the first player.
    pub fn winning_opening(self) -> bool {
        !self.ultimate
            && self.w <= VERIFIED_SIDE
            && self.w == self.h
            && matches!((self.k, self.w), (2, 2..) | (3, 4..) | (4, 6..))
    }
    pub fn is_ultimate(self) -> bool {
        self.ultimate
    }
    pub fn index(self, s: &str) -> Option<usize> {
        let split = s.find(|c: char| !c.is_ascii_alphabetic())?;
        let (file, rank) = s.split_at(split);
        let mut x = 0usize;
        for b in file.bytes() {
            x = x
                .checked_mul(26)?
                .checked_add((b.to_ascii_uppercase() - b'A' + 1) as usize)?;
        }
        let x = x.checked_sub(1)?;
        if !rank.bytes().all(|b| b.is_ascii_digit()) {
            return None;
        }
        let y = rank.parse::<usize>().ok()?.checked_sub(1)?;
        (x < self.w && y < self.h).then(|| y * self.w + x)
    }
    pub fn name(self, i: usize) -> String {
        let x = i % self.w;
        let letter = char::from(b'A' + (x % 26) as u8);
        if x < 26 {
            format!("{letter}{}", 1 + i / self.w)
        } else {
            format!(
                "{}{letter}{}",
                char::from(b'A' + (x / 26 - 1) as u8),
                1 + i / self.w
            )
        }
    }
}
pub(crate) fn sector(i: usize) -> usize {
    i / 27 * 3 + i % 9 / 3
}
pub(crate) fn local(i: usize) -> usize {
    i / 9 % 3 * 3 + i % 3
}
pub(crate) const TRIPLES: [u16; 8] = [7, 56, 448, 73, 146, 292, 273, 84];
