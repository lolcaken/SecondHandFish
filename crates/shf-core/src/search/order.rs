use super::*;
#[derive(Default)]
pub(super) struct Order {
    pub killers: [[u16; 2]; 32],
    pub history: Vec<i32>,
    pub counter: Vec<u16>,
}
impl Order {
    pub fn record(&mut self, b: &Board, m: usize, d: u8) {
        let k = &mut self.killers[d.min(31) as usize];
        if k[0] != m as u16 {
            *k = [m as u16, k[0]]
        }
        let h = &mut self.history[m + b.size() * b.turn()];
        *h = (*h + i32::from(d).pow(2)).min(3000);
        if let Some(i) = b.last() {
            self.counter[i] = m as u16
        }
    }
    pub fn generate(
        &self,
        b: &Board,
        d: u8,
        tt: Option<usize>,
        out: &mut Vec<(i32, usize)>,
        weight: i32,
    ) {
        out.clear();
        let counter = b.last().map(|m| self.counter[m]);
        for i in b.moves() {
            let [a, z, x, y, c] = b.patterns(i);
            let tactical = if a > 0 {
                9000000
            } else if z > 0 {
                8000000
            } else if x > 0 {
                400000 + x * 20000 + y * 5000
            } else if y > 0 {
                200000 + y * 10000
            } else {
                0
            };
            let bonus = if tt == Some(i) {
                900000
            } else if self.killers[d.min(31) as usize].contains(&(i as u16)) {
                3500
            } else if counter == Some(i as u16) {
                2500
            } else {
                0
            };
            out.push((
                tactical + bonus + c * weight + self.history[i + b.turn() * b.size()],
                i,
            ))
        }
        out.sort_unstable_by(|a, b| b.cmp(a));
    }
}
/// Only use transformations that preserve every stone's colour.
pub(super) fn orbits(b: &Board) -> Vec<usize> {
    let (w, h, _) = b.r.dimensions();
    let mut rep: Vec<_> = (0..b.size()).collect();
    if b.r.ultimate {
        return rep;
    }
    for t in 1..if w == h { 8 } else { 4 } {
        let map = |i: usize| {
            let (mut x, mut y) = (i % w, i / w);
            if t & 1 > 0 {
                x = w - 1 - x
            }
            if t & 2 > 0 {
                y = h - 1 - y
            }
            if t & 4 > 0 {
                std::mem::swap(&mut x, &mut y)
            }
            y * w + x
        };
        if (0..b.size()).all(|i| b.cell(i) == b.cell(map(i))) {
            for (i, r) in rep.iter_mut().enumerate() {
                *r = (*r).min(map(i))
            }
        }
    }
    rep
}
