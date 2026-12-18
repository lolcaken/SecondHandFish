#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Rules {
    pub(crate) w: usize,
    pub(crate) h: usize,
    pub(crate) k: usize,
    pub(crate) ultimate: bool,
}
impl Rules {
    pub fn new(w: usize, h: usize, k: usize) -> Result<Self, String> {
        if !(1..=19).contains(&w) || !(1..=19).contains(&h) || !(2..=w.max(h)).contains(&k) {
            return Err("dimensions must be 1..19, K 2..longest side".into());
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
    pub fn is_ultimate(self) -> bool {
        self.ultimate
    }
    pub fn index(self, s: &str) -> Option<usize> {
        let (&x, rest) = s.as_bytes().split_first()?;
        let x = x.to_ascii_uppercase().checked_sub(b'A')? as usize;
        if !rest.iter().all(u8::is_ascii_digit) {
            return None;
        }
        let y = std::str::from_utf8(rest)
            .ok()?
            .parse::<usize>()
            .ok()?
            .checked_sub(1)?;
        (x < self.w && y < self.h).then(|| y * self.w + x)
    }
    pub fn name(self, i: usize) -> String {
        format!("{}{}", (65 + (i % self.w) as u8) as char, 1 + i / self.w)
    }
}
pub(crate) fn sector(i: usize) -> usize {
    i / 27 * 3 + i % 9 / 3
}
pub(crate) fn local(i: usize) -> usize {
    i / 9 % 3 * 3 + i % 3
}
pub(crate) const TRIPLES: [u16; 8] = [7, 56, 448, 73, 146, 292, 273, 84];
