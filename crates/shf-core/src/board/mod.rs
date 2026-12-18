use crate::{bitboard::Bits, evaluation::value, hashing::key, rules::*};
use std::sync::Arc;
struct Geometry {
    through: Vec<Vec<usize>>,
    lines: Vec<Vec<usize>>,
    center: Vec<i32>,
}
#[derive(Clone, Copy, Default)]
struct Meta {
    won: [u16; 2],
    closed: u16,
    next: Option<usize>,
    result: u8,
}
#[derive(Clone)]
pub struct Board {
    pub(crate) r: Rules,
    g: Arc<Geometry>,
    bits: [Bits; 2],
    counts: Vec<[u8; 2]>,
    sum: i32,
    pub(crate) urgent: usize,
    pub(crate) pressure: i32,
    hash: u64,
    meta: Meta,
    log: Vec<(usize, Meta)>,
}
impl Board {
    pub fn new(r: Rules) -> Self {
        let n = r.w * r.h;
        let mut g = Geometry {
            through: vec![vec![]; n],
            lines: vec![],
            center: vec![],
        };
        for i in 0..n {
            let x = (i % r.w) as i32;
            let y = (i / r.w) as i32;
            g.center
                .push(40 - (2 * x + 1 - r.w as i32).abs() - (2 * y + 1 - r.h as i32).abs());
            for (dx, dy) in [(1, 0), (0, 1), (1, 1), (-1, 1)] {
                let a = x + dx * (r.k as i32 - 1);
                let b = y + dy * (r.k as i32 - 1);
                if a < 0 || a >= r.w as i32 || b >= r.h as i32 {
                    continue;
                }
                let end = b as usize * r.w + a as usize;
                if r.ultimate && sector(i) != sector(end) {
                    continue;
                }
                let line: Vec<_> = (0..r.k).map(|j| i + j * ((end - i) / (r.k - 1))).collect();
                for &p in &line {
                    g.through[p].push(g.lines.len())
                }
                g.lines.push(line)
            }
        }
        Self {
            r,
            counts: vec![[0; 2]; g.lines.len()],
            g: Arc::new(g),
            bits: [Bits::default(); 2],
            sum: 0,
            urgent: 0,
            pressure: 0,
            hash: 0,
            meta: Meta::default(),
            log: Vec::with_capacity(n),
        }
    }
    pub fn rules(&self) -> Rules {
        self.r
    }
    pub fn size(&self) -> usize {
        self.r.w * self.r.h
    }
    pub fn ply(&self) -> usize {
        self.log.len()
    }
    pub fn turn(&self) -> usize {
        self.ply() % 2
    }
    pub fn result(&self) -> u8 {
        self.meta.result
    }
    pub fn hash(&self) -> u64 {
        self.hash ^ key(800 + self.meta.next.unwrap_or(9) as u64)
    }
    pub fn cell(&self, i: usize) -> u8 {
        if self.bits[0].has(i) {
            1
        } else if self.bits[1].has(i) {
            2
        } else {
            0
        }
    }
    pub fn sectors(&self) -> [u8; 9] {
        std::array::from_fn(|i| {
            let m = 1 << i;
            if self.meta.won[0] & m != 0 {
                1
            } else if self.meta.won[1] & m != 0 {
                2
            } else if self.meta.closed & m != 0 {
                3
            } else {
                0
            }
        })
    }
    pub fn last(&self) -> Option<usize> {
        self.log.last().map(|x| x.0)
    }
    pub fn legal(&self, i: usize) -> bool {
        i < self.size()
            && self.result() == 0
            && self.cell(i) == 0
            && (!self.r.ultimate
                || (self.meta.closed & (1 << sector(i)) == 0
                    && self.meta.next.is_none_or(|n| n == sector(i))))
    }
    pub fn moves(&self) -> impl Iterator<Item = usize> + '_ {
        (0..self.size()).filter(|&i| self.legal(i))
    }
    fn update(&mut self, i: usize, t: usize, add: bool) -> bool {
        self.bits[t].toggle(i);
        self.hash ^= key((2 * i + t) as u64);
        let mut won = false;
        for &l in &self.g.through[i] {
            let c = &mut self.counts[l];
            let v = value(*c, self.r.k);
            self.sum -= v;
            self.urgent -= usize::from(v.abs() == 1600);
            self.pressure -= if v.abs() == 110 { v.signum() } else { 0 };
            if add {
                c[t] += 1
            } else {
                c[t] -= 1
            }
            let v = value(*c, self.r.k);
            self.sum += v;
            self.urgent += usize::from(v.abs() == 1600);
            self.pressure += if v.abs() == 110 { v.signum() } else { 0 };
            won |= c[t] as usize == self.r.k;
        }
        won
    }
    pub fn play(&mut self, i: usize) -> Result<(), String> {
        if !self.legal(i) {
            return Err("illegal move".into());
        }
        let t = self.turn();
        self.log.push((i, self.meta));
        let mut win = self.update(i, t, true);
        if self.r.ultimate {
            let s = sector(i);
            if win {
                self.meta.won[t] |= 1 << s
            }
            if win || (0..9).all(|j| self.cell(s / 3 * 27 + s % 3 * 3 + j / 3 * 9 + j % 3) > 0) {
                self.meta.closed |= 1 << s
            }
            self.meta.next = (self.meta.closed & (1 << local(i)) == 0).then(|| local(i));
            win = TRIPLES.iter().any(|&m| self.meta.won[t] & m == m)
        }
        if win {
            self.meta.result = t as u8 + 1
        } else if self.ply() == self.size() || self.meta.closed == 511 {
            self.meta.result = 3
        }
        Ok(())
    }
    pub fn undo(&mut self) {
        if let Some((i, m)) = self.log.pop() {
            self.meta = m;
            self.update(i, self.turn(), false);
        }
    }
    pub(crate) fn weighted(&self, w: i32) -> i32 {
        self.eval()
            + if self.r.ultimate {
                0
            } else {
                self.pressure * (w - 12) * if self.turn() == 0 { 1 } else { -1 }
            }
    }
    pub fn eval(&self) -> i32 {
        let mut v = self.sum;
        if self.r.ultimate {
            v = 0;
            for (j, c) in self.counts.iter().enumerate() {
                if self.meta.closed & (1 << sector(self.g.lines[j][0])) == 0 {
                    v += value(*c, 3)
                }
            }
            for m in TRIPLES {
                v += 20 * value(self.meta.won.map(|x| (x & m).count_ones() as u8), 3)
            }
        }
        v.clamp(-400000, 400000) * if self.turn() == 0 { 1 } else { -1 }
    }
    pub(crate) fn patterns(&self, i: usize) -> [i32; 5] {
        let mut p = [0, 0, 0, 0, self.g.center[i]];
        let t = self.turn();
        for &l in &self.g.through[i] {
            let c = self.counts[l];
            for j in 0..2 {
                if c[1 ^ (t ^ j)] == 0 {
                    let left = self.r.k - 1 - c[t ^ j] as usize;
                    match left {
                        0 => p[j] += 1,
                        1 => p[2 + j] += 1,
                        _ => p[4] += if left == 2 { 14 } else { 3 },
                    }
                }
            }
        }
        p
    }
    pub fn compact(&self) -> [u128; 2] {
        self.bits.map(Bits::small)
    }
    pub fn perft(&mut self, d: u32) -> u64 {
        if d == 0 {
            return 1;
        }
        let mut n = 0;
        for i in 0..self.size() {
            if self.legal(i) {
                self.play(i).unwrap();
                n += self.perft(d - 1);
                self.undo()
            }
        }
        n
    }
}
impl Board {
    pub(crate) fn creates_three(&self, i: usize) -> bool {
        let t = self.turn();
        self.g.through[i]
            .iter()
            .any(|&l| self.counts[l][1 - t] == 0 && self.counts[l][t] as usize + 3 == self.r.k)
    }
    pub fn replay(r: Rules, moves: &[usize]) -> Result<Self, String> {
        let mut b = Self::new(r);
        for &i in moves {
            b.play(i)?
        }
        Ok(b)
    }
}
#[cfg(test)]
mod checks {
    use super::*;
    #[test]
    fn reconstructed_hash_and_threats() {
        for r in [
            Rules::ultimate(),
            Rules::new(19, 19, 5).unwrap(),
            Rules::new(7, 12, 4).unwrap(),
        ] {
            let mut b = Board::new(r);
            for step in 0..200 {
                let list = b.moves().collect::<Vec<_>>();
                if list.is_empty() {
                    break;
                }
                b.play(list[step * 97 % list.len()]).unwrap();
                let mut z = key(800 + b.meta.next.unwrap_or(9) as u64);
                for i in 0..b.size() {
                    if b.cell(i) > 0 {
                        z ^= key((i * 2 + b.cell(i) as usize - 1) as u64)
                    }
                }
                assert_eq!(b.hash(), z);
                assert_eq!(
                    b.urgent,
                    b.counts
                        .iter()
                        .filter(|&&c| value(c, r.k).abs() == 1600)
                        .count()
                );
            }
        }
    }
}
