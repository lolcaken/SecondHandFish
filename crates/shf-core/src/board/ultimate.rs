use super::*;

impl Board {
    /// Score local threats by their actual relevance to a live macro line.
    /// Drawn sectors obstruct both players, even when neither owns them.
    pub(super) fn ultimate_eval(&self) -> i32 {
        let t = self.turn();
        let [x, o] = self.meta.won;
        let drawn = self.meta.closed & !(x | o);
        let mut v = 0;
        let mut critical = [0u16; 2];
        let mut relevance = [0u8; 9];
        for m in TRIPLES {
            let [a, b] = [x, o].map(|s| (s & m).count_ones());
            if m & drawn != 0 || a * b != 0 {
                continue;
            }
            let mut cells = m & !self.meta.closed;
            let n = a + b;
            if n == 2 {
                critical[usize::from(b > 0)] |= cells
            }
            let weight = [0, 1250, 6700, 100000][n as usize];
            v += if a > 0 { weight } else { -weight };
            while cells != 0 {
                relevance[cells.trailing_zeros() as usize] += 1 + n as u8;
                cells &= cells - 1;
            }
        }
        v += 1000 * (x.count_ones() as i32 - o.count_ones() as i32);
        for (j, &c) in self.counts.iter().enumerate() {
            let s = sector(self.g.lines[j][0]);
            let m = 1 << s;
            if self.meta.closed & m != 0 || c[0] * c[1] != 0 || c == [0, 0] {
                continue;
            }
            let owner = usize::from(c[1] > 0);
            let weight = if c[owner] == 2 {
                if critical[owner] & m != 0 { 155 } else { 60 }
            } else {
                9
            };
            let local = weight * (1 + i32::from(relevance[s]));
            v += if owner == 0 { local } else { -local }
        }
        // The forced destination determines whether a sector can be
        // claimed immediately. Sending the opponent to a closed sector
        // concedes freedom to play in any unfinished board.
        let mut tempo = if self.meta.next.is_none() && self.ply() != 0 {
            400
        } else {
            0
        };
        for i in self.winning_moves(t) {
            let s = sector(i);
            if self.legal(i) {
                if critical[t] & (1 << s) != 0 {
                    return 400000;
                }
                tempo = tempo.max(1800 + 300 * i32::from(relevance[s]));
            }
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
        if self.meta.closed & (1 << target) != 0 {
            p[4] -= 300
        } else if target != s
            && self
                .winning_moves(1 - self.turn())
                .any(|q| sector(q) == target)
        {
            p[4] -= 450
        }
    }
}
