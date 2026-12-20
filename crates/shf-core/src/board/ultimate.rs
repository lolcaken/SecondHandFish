use super::*;

impl Board {
    /// Estimate control of each unfinished board for each side.
    /// Products across macro lines reward control of the *same* three
    /// sectors. A capture or draw removes all blocked macro lines.
    pub(super) fn ultimate_eval(&self) -> i32 {
        let t = self.turn();
        let mut local_scores = [[0i32; 2]; 9];
        for (j, &c) in self.counts.iter().enumerate() {
            let s = sector(self.g.lines[j].start as usize);
            if self.meta.closed & (1 << s) != 0 || (c[0] > 0 && c[1] > 0) {
                continue;
            }
            for side in 0..2 {
                if c[1 - side] == 0 {
                    local_scores[s][side] += [2, 6, 25, 0][c[side] as usize];
                }
            }
        }
        let mut values = [[0i32; 2]; 9];
        let mut v = 0;
        for (s, pair) in values.iter_mut().enumerate() {
            let [a, b] = local_scores[s];
            for (side, value) in pair.iter_mut().enumerate() {
                *value = if self.meta.won[side] & (1 << s) != 0 {
                    100
                } else {
                    local_scores[s][side] * 100 / (a + b + 32)
                };
            }
            v += 12 * (pair[0] - pair[1]);
        }
        let mut influence = [[0; 2]; 9];
        for m in TRIPLES {
            let a = m.trailing_zeros() as usize;
            let rest = m & (m - 1);
            let b = rest.trailing_zeros() as usize;
            let c = (rest & (rest - 1)).trailing_zeros() as usize;
            for side in 0..2 {
                let [x, y, z] = [a, b, c].map(|s| values[s][side]);
                let line = x * y * z / 40;
                v += if side == 0 { line } else { -line };
                influence[a][side] += y * z;
                influence[b][side] += x * z;
                influence[c][side] += x * y;
            }
        }
        let mut tempo = if self.meta.next.is_none() && self.ply() != 0 {
            1400
        } else {
            0
        };
        for i in self.winning_moves(t).filter(|&i| self.legal(i)) {
            let s = sector(i);
            if self.macro_targets(t) & (1 << s) != 0 {
                return 400000;
            }
            let gain =
                (100 - values[s][t]) * influence[s][t] + values[s][1 - t] * influence[s][1 - t];
            tempo = tempo.max(600 + gain / 80);
        }
        (tempo + if t == 0 { v } else { -v }).clamp(-300000, 300000)
    }
    pub(super) fn sector_priority(&self, i: usize, p: &mut [i32; 5]) {
        let s = sector(i);
        let target = local(i);
        for side in 0..2 {
            let t = self.turn() ^ side;
            if p[side] != 0 {
                p[side + 2] += 5;
                let m = self.meta.won[t] | (1 << s);
                if TRIPLES.iter().all(|&a| m & a != a) {
                    p[side] = 0
                }
            }
        }
        let other = 1 - self.turn();
        let closed_destination = self.meta.closed & (1 << target) != 0;
        let sectors = if closed_destination {
            !self.meta.closed
        } else {
            1 << target
        };
        let critical = self.macro_targets(other) & sectors;
        if critical != 0
            && self.winning_moves(other).any(|q| {
                let bit = 1 << sector(q);
                critical & bit != 0 && q != i
            })
        {
            // The opponent can usually finish the macro line from this destination.
            // This ordering hint is verified by search after the move is made.
            p[4] -= 1_500;
        } else if closed_destination {
            p[4] -= 300;
        } else if target != s && self.winning_moves(other).any(|q| sector(q) == target) {
            p[4] -= 450;
        }
    }
}

impl Board {
    pub(crate) fn macro_targets(&self, side: usize) -> u16 {
        let owned = self.meta.won[side];
        if owned.count_ones() < 2 {
            return 0;
        }
        TRIPLES.iter().fold(0, |targets, &line| {
            if (line & owned).count_ones() == 2 {
                targets | (line & !self.meta.closed)
            } else {
                targets
            }
        })
    }

    pub(crate) fn ultimate_win_now(&self) -> Option<usize> {
        let targets = self.macro_targets(self.turn());
        if targets == 0 || self.meta.next.is_some_and(|s| targets & (1 << s) == 0) {
            return None;
        }
        self.winning_moves(self.turn())
            .find(|&m| targets & (1 << sector(m)) != 0 && self.legal(m))
    }
}
