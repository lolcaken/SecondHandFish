use super::*;
static FOUR: [u16; 6561] = include!(concat!(env!("OUT_DIR"), "/shapes4.rs"));
static FIVE: [u16; 6561] = include!(concat!(env!("OUT_DIR"), "/shapes5.rs"));

#[derive(Clone, Copy, Default)]
pub(super) struct Point {
    codes: [[u16; 2]; 4],
    sums: [u16; 2],
}

pub(super) struct Ray {
    target: u16,
    direction: u8,
    unit: u16,
}

impl Geometry {
    pub(super) fn init_shapes(&mut self, r: Rules) -> Vec<Point> {
        if !matches!(r.k, 4 | 5) || r.w * r.h <= 16 {
            return vec![];
        }
        self.shapes = if r.k == 4 { &FOUR } else { &FIVE };
        let mut points = vec![Point::default(); r.w * r.h];
        self.rays = (0..points.len()).map(|_| Vec::with_capacity(32)).collect();
        for (i, p) in points.iter_mut().enumerate() {
            for (dir, (dx, dy)) in [(1, 0), (0, 1), (1, 1), (-1, 1)].into_iter().enumerate() {
                let mut code = 0;
                let mut unit = 1;
                for offset in [-4, -3, -2, -1, 1, 2, 3, 4] {
                    let x = (i % r.w) as i32 + dx * offset;
                    let y = (i / r.w) as i32 + dy * offset;
                    if x < 0 || y < 0 || x as usize >= r.w || y as usize >= r.h {
                        code += 2 * unit;
                    } else if offset.abs() < r.k as i32 {
                        self.rays[y as usize * r.w + x as usize].push(Ray {
                            target: i as u16,
                            direction: dir as u8,
                            unit,
                        });
                    }
                    unit *= 3;
                }
                p.codes[dir] = [code; 2];
                p.sums[0] += self.shapes[code as usize];
            }
            p.sums[1] = p.sums[0];
        }
        points
    }
}

// Base five keeps counts from four directions separate. A double-ended
// four counts twice. Higher values are ordering hints, never win proofs.
const fn score(n: usize) -> i32 {
    let fours = n / 625;
    let open = n / 125 % 5;
    let three = n / 25 % 5;
    let two = n / 5 % 5;
    let other = n % 5;
    let bonus = if fours >= 2 {
        2400
    } else if fours > 0 && open > 0 {
        1250
    } else if open >= 2 {
        960
    } else if fours > 0 && three > 0 {
        180
    } else if open > 0 && three > 0 {
        130
    } else {
        0
    };
    (bonus + 90 * fours + 115 * open + 19 * three + 6 * two + other) as i32
}
static VALUES: [i32; 12501] = {
    let mut values = [0; 12501];
    let mut i = 0;
    while i < values.len() {
        values[i] = score(i);
        i += 1;
    }
    values
};

impl Board {
    pub(super) fn update_shapes(&mut self, i: usize, side: usize, add: bool) {
        if self.points.is_empty() {
            return;
        }
        for t in 0..2 {
            let v = VALUES[self.points[i].sums[t] as usize];
            self.potential[t] += if add { -v } else { v };
            if v >= 900 {
                self.combinations[t].toggle(i);
            }
        }
        for ray in &self.g.rays[i] {
            let q = ray.target as usize;
            if self.bits[0].has(q) || self.bits[1].has(q) {
                continue;
            }
            let point = &mut self.points[q];
            let code = &mut point.codes[ray.direction as usize];
            for (t, c) in code.iter_mut().enumerate() {
                let before = self.g.shapes[*c as usize];
                let delta = ray.unit << (t ^ side);
                *c = if add { *c + delta } else { *c - delta };
                let after = self.g.shapes[*c as usize];
                if before != after {
                    let sum = &mut point.sums[t];
                    let old = VALUES[*sum as usize];
                    *sum = *sum - before + after;
                    let new = VALUES[*sum as usize];
                    self.potential[t] += new - old;
                    if (old >= 900) != (new >= 900) {
                        self.combinations[t].toggle(q);
                    }
                }
            }
        }
    }
    // Double open three, four plus open three, or two winning endpoints.
    // Only the last is automatically decisive. Search must test defenses.
    pub(crate) fn combinations(&self) -> &Bits {
        &self.combinations[self.turn()]
    }
    pub(crate) fn creates_open(&self, i: usize) -> bool {
        !(self.points[i].sums[self.turn()] / 125).is_multiple_of(5)
    }
    pub(crate) fn shape_scores(&self, i: usize) -> Option<([i32; 5], [i32; 2])> {
        let p = self.points.get(i)?;
        let t = self.turn();
        let [us, them] = [t, 1 - t].map(|s| p.sums[s] as usize);
        Some((
            [
                self.threats[i][t] as i32,
                self.threats[i][1 - t] as i32,
                (us / 625) as i32,
                (them / 625) as i32,
                self.g.center[i],
            ],
            [VALUES[us], VALUES[them]],
        ))
    }
}

pub(super) fn initial(points: &[Point]) -> [i32; 2] {
    [points.iter().map(|p| VALUES[p.sums[0] as usize]).sum(); 2]
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn incremental_rays_match_window_counts_in_both_directions() {
        for (w, h, k) in [(6, 6, 4), (9, 15, 4), (19, 19, 5), (32, 32, 5)] {
            let mut b = Board::new(Rules::new(w, h, k).unwrap());
            let mut seed = 141u64;
            for step in 0..120 {
                if b.result() == 0 {
                    let mut sums = [0; 2];
                    for i in b.moves() {
                        let raw = b.patterns(i);
                        let (fast, values) = b.shape_scores(i).unwrap();
                        for t in 0..2 {
                            sums[t ^ b.turn()] += values[t];
                            assert_eq!(b.combinations[t ^ b.turn()].has(i), values[t] >= 900);
                            if raw[t] == 0 {
                                assert_eq!(fast[2 + t].min(2), raw[2 + t].min(2));
                            }
                        }
                    }
                    assert_eq!(b.potential, sums);
                }
                if step < 60 && b.result() == 0 {
                    seed = seed.wrapping_mul(6364136223846793005).wrapping_add(1);
                    let next = b
                        .moves()
                        .nth((seed as usize) % (b.size() - b.ply()))
                        .unwrap();
                    b.play(next).unwrap();
                } else {
                    b.undo();
                }
            }
            assert_eq!(b.ply(), 0);
        }
    }
}
