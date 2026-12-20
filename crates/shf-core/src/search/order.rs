use super::*;
#[derive(Default)]
pub(super) struct Order {
    pub killers: [[u32; 2]; 32],
    pub history: Vec<i32>,
    pub counter: Vec<u32>,
}
impl Order {
    pub fn record(&mut self, b: &Board, m: usize, d: u8) {
        let k = &mut self.killers[d.min(31) as usize];
        if k[0] != m as u32 {
            *k = [m as u32, k[0]]
        }
        let h = &mut self.history[m + b.size() * b.turn()];
        *h = (*h + i32::from(d).pow(2)).min(3000);
        if let Some(i) = b.last() {
            self.counter[i] = m as u32
        }
    }
    pub fn generate(
        &self,
        b: &Board,
        d: u8,
        tt: Option<usize>,
        out: &mut Vec<(i32, usize)>,
        weight: i32,
        selective: bool,
    ) {
        out.clear();
        let counter = b.last().map(|m| self.counter[m]);
        let prune = selective && !b.r.ultimate && b.size() > 36 && b.ply() != 0;
        let mut tactical_count = 0;
        let rank = |i| {
            let ([a, z, x, y, c], shapes) = if b.r.k >= 6 {
                (b.long_patterns(i), [0; 2])
            } else {
                b.shape_scores(i).unwrap_or_else(|| (b.patterns(i), [0; 2]))
            };
            let tactical = if a > 0 {
                9000000
            } else if z > 0 {
                8000000
            } else if x >= 2 && !b.r.ultimate {
                4000000
            } else if y >= 2 && !b.r.ultimate {
                2500000 + x * 50000
            } else if shapes[0] >= 900 {
                1800000
            } else if shapes[1] >= 900 {
                1100000
            } else if x > 0 {
                400000 + x * 20000 + y * 5000
            } else if shapes[0] >= 115 {
                350000
            } else if shapes[1] >= 115 {
                300000
            } else if y > 0 {
                200000 + y * 10000
            } else {
                0
            };
            let bonus = if tt == Some(i) {
                900000
            } else if self.killers[d.min(31) as usize].contains(&(i as u32)) {
                3500
            } else if counter == Some(i as u32) {
                2500
            } else {
                0
            };
            tactical_count += usize::from(tactical > 0 || bonus >= 900000);
            out.push((
                tactical
                    + bonus
                    + c * weight
                    + shapes[0].min(2000) * 160
                    + shapes[1].min(2000) * 125
                    + self.history[i + b.turn() * b.size()],
                i,
            ))
        };
        if prune {
            b.nearby_moves().for_each(rank);
            let count = if d == 0 {
                out.len()
            } else {
                (5 + d as usize).max(tactical_count)
            };
            if count < out.len() {
                out.select_nth_unstable_by(count, |a, b| b.cmp(a));
                out.truncate(count)
            }
        } else {
            b.moves().for_each(rank);
        }
        out.sort_unstable_by(|a, b| b.cmp(a));
    }
}
pub(super) fn transform(b: &Board, i: usize, t: u8) -> usize {
    let (w, h, _) = b.r.dimensions();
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
}
/// Only use transformations that preserve every stone's colour.
/// Keep the forward map for reconstructing complete symmetric variations.
pub(super) fn orbits(b: &Board) -> (Vec<usize>, Vec<u8>) {
    let mut rep: Vec<_> = (0..b.size()).collect();
    let mut transforms = vec![0; b.size()];
    if !b.r.ultimate {
        for t in 1..if b.r.w == b.r.h { 8 } else { 4 } {
            if (0..b.size()).all(|i| b.cell(i) == b.cell(transform(b, i, t))) {
                for i in 0..b.size() {
                    let j = transform(b, i, t);
                    if i < rep[j] {
                        rep[j] = i;
                        transforms[j] = t
                    }
                }
            }
        }
    }
    (rep, transforms)
}
