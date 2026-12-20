use crate::{
    bitboard::Bits,
    evaluation::{potential, value},
    hashing::key,
    rules::*,
};
use std::sync::Arc;
mod patterns;
mod ultimate;
// Window cells and the windows through a square in each direction
// are arithmetic progressions. Keep just the first index, step and length.
#[derive(Clone, Copy, Default)]
struct Span {
    start: u32,
    step: u16,
    len: u16,
}
impl Span {
    fn indices(self) -> impl Iterator<Item = usize> {
        (0..self.len as usize).map(move |i| self.start as usize + i * self.step as usize)
    }
    fn push(&mut self, index: usize) {
        match self.len {
            0 => self.start = index as u32,
            1 => self.step = (index - self.start as usize) as u16,
            _ => debug_assert_eq!(
                index,
                self.start as usize + self.len as usize * self.step as usize
            ),
        }
        self.len += 1;
    }
}
#[derive(Clone, Copy, Default)]
struct Cross([Span; 4]);
impl Cross {
    fn indices(self) -> impl Iterator<Item = usize> {
        self.0.into_iter().flat_map(Span::indices)
    }
}
struct Geometry {
    shapes: &'static [u16],
    rays: Vec<Vec<patterns::Ray>>,
    through: Vec<Cross>,
    lines: Vec<Span>,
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
    points: Vec<patterns::Point>,
    potential: [i32; 2],
    combinations: [Bits; 2],
    pub(crate) r: Rules,
    g: Arc<Geometry>,
    bits: [Bits; 2],
    counts: Vec<[u16; 2]>,
    frontier: Bits,
    neighbors: Vec<u8>,
    sum: i32,
    // K >= 6 has no short ternary lookup. Accumulate each live window's
    // contribution to move ordering instead of scanning every ray per move.
    influence: Vec<[i32; 2]>,
    blocked: usize,
    // XOR of indices of empty cells in each line. When there are just two
    // left, this gives the other endpoint without rescanning the window.
    vacant: Vec<u16>,
    threats: Vec<[u16; 2]>,
    winning: [Bits; 2],
    fork_count: Vec<[u16; 2]>,
    forks: [Bits; 2],
    forcing: [Bits; 2],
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
            shapes: &[],
            rays: vec![],
            through: vec![Cross::default(); n],
            lines: vec![],
            center: vec![],
        };
        for i in 0..n {
            let x = (i % r.w) as i32;
            let y = (i / r.w) as i32;
            g.center
                .push(40 - (2 * x + 1 - r.w as i32).abs() - (2 * y + 1 - r.h as i32).abs());
        }
        for (dir, (dx, dy)) in [(1, 0), (0, 1), (1, 1), (-1, 1)].into_iter().enumerate() {
            for i in 0..n {
                let x = (i % r.w) as i32;
                let y = (i / r.w) as i32;
                let a = x + dx * (r.k as i32 - 1);
                let b = y + dy * (r.k as i32 - 1);
                if a < 0 || a >= r.w as i32 || b >= r.h as i32 {
                    continue;
                }
                let end = b as usize * r.w + a as usize;
                if r.ultimate && sector(i) != sector(end) {
                    continue;
                }
                let line = Span {
                    start: i as u32,
                    step: ((end - i) / (r.k - 1)) as u16,
                    len: r.k as u16,
                };
                for p in line.indices() {
                    g.through[p].0[dir].push(g.lines.len())
                }
                g.lines.push(line)
            }
        }
        let points = g.init_shapes(r);
        let potential = patterns::initial(&points);
        Self {
            points,
            potential,
            combinations: std::array::from_fn(|_| Bits::new(n)),
            influence: if r.k >= 6 {
                g.through
                    .iter()
                    .map(|v| [v.indices().count() as i32; 2])
                    .collect()
            } else {
                Vec::new()
            },
            blocked: 0,
            r,
            counts: vec![[0; 2]; g.lines.len()],
            vacant: g
                .lines
                .iter()
                .map(|line| line.indices().fold(0, |x, i| x ^ i as u16))
                .collect(),
            threats: vec![[0; 2]; n],
            winning: std::array::from_fn(|_| Bits::new(n)),
            fork_count: vec![[0; 2]; n],
            forks: std::array::from_fn(|_| Bits::new(n)),
            forcing: std::array::from_fn(|_| Bits::new(n)),
            g: Arc::new(g),
            bits: std::array::from_fn(|_| Bits::new(n)),
            frontier: Bits::new(n),
            neighbors: vec![0; n],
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
        self.hash ^ key(2 * (MAX_SIDE * MAX_SIDE) as u64 + self.meta.next.unwrap_or(9) as u64)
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
        self.update_shapes(i, t, add);
        self.hash ^= key((2 * i + t) as u64);
        let mut won = false;
        for l in self.g.through[i].indices() {
            let mut c = self.counts[l];
            let v = value(c, self.r.k);
            if v.abs() == 110 && !self.r.ultimate {
                self.update_fork_count(l, i, add, usize::from(v < 0), false);
            }
            self.sum -= v;
            if v.abs() == 1600 {
                self.urgent -= 1;
                let owner = usize::from(v < 0);
                let q = self.vacant[l] as usize;
                self.threats[q][owner] -= 1;
                if self.threats[q][owner] == 0 {
                    self.winning[owner].toggle(q)
                }
            }
            self.vacant[l] ^= i as u16;
            self.pressure -= if v.abs() == 110 { v.signum() } else { 0 };
            if add {
                c[t] += 1
            } else {
                c[t] -= 1
            }
            if self.r.k >= 6 {
                let old = potential(self.counts[l], self.r.k);
                let new = potential(c, self.r.k);
                if old != new {
                    self.blocked += usize::from(new == [0, 0]);
                    self.blocked -= usize::from(old == [0, 0]);
                    for q in self.g.lines[l].indices() {
                        let influence = &mut self.influence[q];
                        influence[0] += new[0] - old[0];
                        influence[1] += new[1] - old[1];
                    }
                }
            }
            self.counts[l] = c;
            let v = value(c, self.r.k);
            if v.abs() == 110 && !self.r.ultimate {
                self.update_fork_count(l, i, !add, usize::from(v < 0), true);
            }
            self.sum += v;
            if v.abs() == 1600 {
                self.urgent += 1;
                let owner = usize::from(v < 0);
                let q = self.vacant[l] as usize;
                self.threats[q][owner] += 1;
                if self.threats[q][owner] == 1 {
                    self.winning[owner].toggle(q)
                }
            }
            self.pressure += if v.abs() == 110 { v.signum() } else { 0 };
            won |= c[t] as usize == self.r.k;
        }
        self.bits[t].toggle(i);
        won
    }

    // The occupancy bit is toggled after all affected windows are updated.
    // Measure the state of the played cell separately for the old and new counts.
    fn update_fork_count(
        &mut self,
        line: usize,
        played: usize,
        played_empty: bool,
        side: usize,
        insert: bool,
    ) {
        let occupied = [&self.bits[0], &self.bits[1]];
        let empty = self.g.lines[line].indices().filter(|&cell| {
            if cell == played {
                played_empty
            } else {
                !occupied[0].has(cell) && !occupied[1].has(cell)
            }
        });
        for cell in empty {
            let count = &mut self.fork_count[cell][side];
            if insert {
                *count += 1;
                if *count == 1 {
                    self.forcing[side].toggle(cell);
                } else if *count == 2 {
                    self.forks[side].toggle(cell);
                }
            } else {
                if *count == 1 {
                    self.forcing[side].toggle(cell);
                } else if *count == 2 {
                    self.forks[side].toggle(cell);
                }
                *count -= 1;
            }
        }
    }

    pub(crate) fn fork_moves(&self, side: usize) -> impl Iterator<Item = usize> + '_ {
        self.forks[side]
            .cells(self.size())
            .filter(move |&cell| self.patterns(cell)[2 + (self.turn() ^ side)] >= 2)
    }
    pub(crate) fn forcing_moves(&self, side: usize) -> impl Iterator<Item = usize> + '_ {
        self.forcing[side].cells(self.size())
    }

    // Before a fork the only quiet defenses occupy its center or remove
    // all but one endpoint. Against several forks they must do both jobs.
    // A counter-threat can also force the attacker to respond elsewhere.
    pub(crate) fn fork_defenses(&self) -> Option<Bits> {
        let other = 1 - self.turn();
        let mut allowed: Option<Bits> = None;
        for m in self.forks[other].cells(self.size()) {
            let mut options = Bits::new(self.size());
            let mut count = 0;
            for line in self.g.through[m].indices() {
                if self.counts[line][other] as usize + 2 != self.r.k {
                    continue;
                }
                if self.counts[line][self.turn()] != 0 {
                    continue;
                }
                let q = self.vacant[line] as usize ^ m;
                if !options.has(q) {
                    options.toggle(q);
                    count += 1;
                    if count > 2 {
                        options = Bits::new(self.size());
                        break;
                    }
                }
            }
            if count < 2 {
                continue;
            }
            options.toggle(m);
            if let Some(set) = &mut allowed {
                for (a, b) in set.0.iter_mut().zip(options.0.iter()) {
                    *a &= b;
                }
            } else {
                allowed = Some(options);
            }
        }
        let mut set = allowed?;
        for (a, b) in set.0.iter_mut().zip(self.forcing[self.turn()].0.iter()) {
            *a |= b;
        }
        Some(set)
    }

    fn adjust_frontier(&mut self, i: usize, add: bool) {
        if self.size() <= 36 || self.r.ultimate {
            return;
        }
        let (x, y) = (i % self.r.w, i / self.r.w);
        for row in y.saturating_sub(2)..=(y + 2).min(self.r.h - 1) {
            for col in x.saturating_sub(2)..=(x + 2).min(self.r.w - 1) {
                let p = row * self.r.w + col;
                let count = &mut self.neighbors[p];
                if add {
                    *count += 1;
                } else {
                    *count -= 1;
                }
                if *count == u8::from(add) {
                    self.frontier.toggle(p);
                }
            }
        }
    }
    pub fn play(&mut self, i: usize) -> Result<(), String> {
        if !self.legal(i) {
            return Err("illegal move".into());
        }
        let t = self.turn();
        self.adjust_frontier(i, true);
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
            self.adjust_frontier(i, false);
            self.meta = m;
            self.update(i, self.turn(), false);
        }
    }
    pub(crate) fn weighted(&self, w: i32) -> i32 {
        self.eval()
            + (self.potential[self.turn()] * 7 - self.potential[1 - self.turn()] * 3) / 4
            + if self.r.ultimate {
                0
            } else {
                self.pressure * (w - 12) * if self.turn() == 0 { 1 } else { -1 }
            }
    }
    pub fn eval(&self) -> i32 {
        if self.result() != 0 {
            return if self.result() == 3 { 0 } else { -450000 };
        }
        if self.r.ultimate {
            return self.ultimate_eval();
        }
        // Immediate threats dominate static scores even when the horizon
        // does not allow another extension. Distinct cells matter here.
        if self.urgent != 0 {
            if self.winning_moves(self.turn()).next().is_some() {
                return 400000;
            }
            if self.winning_moves(1 - self.turn()).nth(1).is_some() {
                return -380000;
            }
        }
        self.sum.clamp(-300000, 300000) * if self.turn() == 0 { 1 } else { -1 }
    }

    /// Cell indices of every completed K-window through the last move.
    /// Ultimate highlights the winning macro sectors in their entirety.
    pub fn winning_cells(&self) -> Vec<usize> {
        if !matches!(self.result(), 1 | 2) {
            return Vec::new();
        }
        let t = self.result() as usize - 1;
        if self.r.ultimate {
            let mask = TRIPLES
                .iter()
                .filter(|&&m| self.meta.won[t] & m == m)
                .fold(0, |a, m| a | m);
            return (0..81).filter(|&i| mask & (1 << sector(i)) != 0).collect();
        }
        let mut cells = Vec::new();
        for l in self.g.through[self.last().unwrap()].indices() {
            if self.counts[l][t] as usize == self.r.k {
                cells.extend(self.g.lines[l].indices())
            }
        }
        cells.sort_unstable();
        cells.dedup();
        cells
    }
    pub(crate) fn nearby_moves(&self) -> impl Iterator<Item = usize> + '_ {
        self.frontier
            .cells(self.size())
            .filter(|&i| self.cell(i) == 0)
    }
    pub(crate) fn winning_moves(&self, t: usize) -> impl Iterator<Item = usize> + '_ {
        self.winning[t].cells(self.size())
    }
    /// Every possible winning window already contains both players.
    /// A conservative shortcut for long targets. Full-board rules stay intact.
    pub fn dead_draw(&self) -> bool {
        self.r.k >= 6 && self.blocked == self.g.lines.len()
    }
    pub(crate) fn long_patterns(&self, i: usize) -> [i32; 5] {
        let t = self.turn();
        let counts = self.fork_count[i];
        if counts[0] >= 2 || counts[1] >= 2 {
            // Overlapping windows can share an endpoint.
            return self.patterns(i);
        }
        let weights = self.influence[i];
        [
            self.threats[i][t] as i32,
            self.threats[i][1 - t] as i32,
            counts[t] as i32,
            counts[1 - t] as i32,
            self.g.center[i] + 3 * weights[t] + 2 * weights[1 - t],
        ]
    }
    pub(crate) fn patterns(&self, i: usize) -> [i32; 5] {
        let t = self.turn();
        let mut p = [
            self.threats[i][t] as i32,
            self.threats[i][1 - t] as i32,
            0,
            0,
            self.g.center[i],
        ];
        let mut seen = [[0u16; 4 * MAX_SIDE]; 2];
        let mut threes = [0i32, 0];
        for l in self.g.through[i].indices() {
            let c = self.counts[l];
            if c == [0, 0] {
                if self.r.k == 2 {
                    p[2] += 1;
                    p[3] += 1
                }
                p[4] += 3;
                continue;
            }
            if c[0] > 0 && c[1] > 0 {
                continue;
            }
            let owner = usize::from(c[1] > 0);
            let side = t ^ owner;
            let left = self.r.k - 1 - c[owner] as usize;
            match left {
                0 => {}
                1 => {
                    let q = self.vacant[l] as usize ^ i;
                    let len = p[2 + side] as usize;
                    if !seen[side][..len].contains(&(q as u16)) {
                        seen[side][len] = q as u16;
                        p[2 + side] += 1
                    }
                }
                2 => threes[side] += 1,
                3 => p[4] += 8,
                _ => p[4] += 4,
            }
        }
        p[4] += threes[0] * 22
            + threes[1] * 18
            + threes[0].min(6).pow(2) * 8
            + threes[1].min(6).pow(2) * 6;
        p[4] = p[4].min(1000);
        if self.r.ultimate {
            self.sector_priority(i, &mut p)
        }
        p
    }
    pub fn compact(&self) -> [u128; 2] {
        self.bits.each_ref().map(Bits::small)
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
            .indices()
            .any(|l| self.counts[l][1 - t] == 0 && self.counts[l][t] as usize + 3 == self.r.k)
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
    fn long_window_state_survives_unmake() {
        for k in [6, 7, 8, 9, 10, 19, 32] {
            let mut b = Board::new(Rules::new(32, 11, k).unwrap());
            for step in 0..=120 {
                let mut weights = vec![[0, 0]; b.size()];
                let mut blocked = 0;
                for window in &b.g.lines {
                    let mut count = [0; 2];
                    for i in window.indices() {
                        if b.cell(i) != 0 {
                            count[usize::from(b.cell(i)) - 1] += 1;
                        }
                    }
                    blocked += usize::from(count[0] > 0 && count[1] > 0);
                    let [x, o] = potential(count, k);
                    for i in window.indices() {
                        weights[i][0] += x;
                        weights[i][1] += o;
                    }
                }
                assert_eq!(b.influence, weights);
                assert_eq!(b.blocked, blocked);
                if step < 60 && b.result() == 0 {
                    let m = b
                        .moves()
                        .nth((97 * step + 17) % (b.size() - b.ply()))
                        .unwrap();
                    b.play(m).unwrap()
                } else if b.ply() > 0 {
                    b.undo()
                }
            }
            assert_eq!(b.ply(), 0);
        }
    }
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
                let mut z = key(2 * (MAX_SIDE * MAX_SIDE) as u64 + b.meta.next.unwrap_or(9) as u64);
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
#[cfg(test)]
mod tactics {
    use super::*;
    #[test]
    fn overlapping_windows_are_not_independent() {
        let mut b =
            Board::replay(Rules::new(6, 6, 5).unwrap(), &[0, 6, 2, 9, 4, 18, 5, 21]).unwrap();
        assert_eq!(b.patterns(1)[2], 1);
        b.play(1).unwrap();
        assert_eq!(b.winning_moves(0).collect::<Vec<_>>(), vec![3]);
        assert_eq!(b.urgent, 2);
        b.play(29).unwrap();
        assert_eq!(b.eval(), 400000);
        b.play(3).unwrap();
        assert_eq!(b.winning_cells(), vec![0, 1, 2, 3, 4, 5]);
        b.undo();
        b.undo();
        b.undo();
        assert!(b.winning_cells().is_empty());
        assert_eq!(b.urgent, 0);
        assert!(b.winning_moves(0).next().is_none());
    }
    #[test]
    fn distinct_winning_points_across_words() {
        let mut b = Board::replay(Rules::new(15, 15, 5).unwrap(), &[61, 0, 62, 15, 64, 5]).unwrap();
        assert!(b.nearby_moves().any(|i| i == 63));
        assert!(!b.nearby_moves().any(|i| i == 224));
        assert_eq!(b.patterns(63)[2], 2);
        b.play(63).unwrap();
        assert_eq!(b.winning_moves(0).collect::<Vec<_>>(), vec![60, 65]);
        assert_eq!(b.eval(), -380000);
        b.play(65).unwrap();
        assert_eq!(b.winning_moves(0).collect::<Vec<_>>(), vec![60]);
    }
    #[test]
    fn ultimate_highlights_won_sectors() {
        let mut b = Board::new(Rules::ultimate());
        for step in 0..81 {
            let moves = b.moves().collect::<Vec<_>>();
            if moves.is_empty() {
                break;
            }
            b.play(moves[step * 13 % moves.len()]).unwrap();
        }
        let cells = b.winning_cells();
        assert!(matches!(b.result(), 1 | 2));
        assert!(cells.len() >= 27);
        for i in cells {
            assert_eq!(b.sectors()[sector(i)], b.result())
        }
        b.undo();
        assert!(b.winning_cells().is_empty());
    }
}
