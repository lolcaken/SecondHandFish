//! Collision-free endgame solver. One ternary digit per initially vacant cell.
use crate::*;
use std::sync::atomic::{AtomicBool, Ordering};
use web_time::Instant;
const FOUR: [u16; 10] = [15, 240, 3840, 61440, 4369, 8738, 17476, 34952, 33825, 4680];
const THREE: [u16; 8] = [7, 56, 448, 73, 146, 292, 273, 84];
struct Solver<'a> {
    memo: Vec<i8>,
    stride: [usize; 16],
    masks: &'static [u16],
    nodes: u64,
    start: Instant,
    stop: &'a AtomicBool,
    ms: u64,
}
impl Solver<'_> {
    // Larger scores win sooner. Negative values prefer the longest resistance.
    fn value(&mut self, us: u16, them: u16, free: u16, id: usize) -> Option<i8> {
        self.nodes += 1;
        if self.nodes % 1024 == 1
            && (self.stop.load(Ordering::Relaxed)
                || self.start.elapsed().as_millis() >= self.ms as u128)
        {
            return None;
        }
        if self.memo[id] != -32 {
            return Some(self.memo[id]);
        }
        let mut forced = 0;
        let n = free.count_ones() as i8;
        let mut best = if free == 0 { 0 } else { -31 };
        for &line in self.masks {
            if them & line == line {
                best = -n - 1;
                break;
            }
            let empty = free & line;
            if empty.is_power_of_two() {
                if them & line == 0 {
                    best = n;
                    continue;
                }
                if us & line == 0 {
                    forced |= empty
                }
            }
        }
        if best == -31 {
            if forced.count_ones() > 1 {
                best = 1 - n
            } else {
                let mut choices = if forced != 0 { forced } else { free };
                while choices != 0 {
                    let bit = choices & choices.wrapping_neg();
                    choices ^= bit;
                    best = best.max(-self.value(
                        them,
                        us | bit,
                        free ^ bit,
                        id + self.stride[bit.trailing_zeros() as usize] * (1 + n as usize % 2),
                    )?);
                }
            }
        }
        self.memo[id] = best;
        Some(best)
    }
}
pub(super) fn solve(b: &Board, l: Limits, stop: &AtomicBool) -> Option<Report> {
    let classic = b.rules().classic();
    if b.result() != 0
        || (!classic
            && (b.rules().dimensions() != (4, 4, 4)
                || b.ply() < 4
                || l.nodes != u64::MAX && l.nodes != u32::MAX as u64
                || l.ms < 50))
    {
        return None;
    }
    let start = Instant::now();
    let mut stride = [0; 16];
    let mut len = 1;
    let mut free = 0u16;
    for i in b.moves() {
        stride[i] = len;
        len *= 3;
        free |= 1 << i
    }
    let mut s = Solver {
        memo: vec![-32; len],
        stride,
        masks: if classic { &THREE } else { &FOUR },
        nodes: 0,
        start,
        stop,
        ms: if classic { u64::MAX } else { l.ms / 2 },
    };
    let bits = b.compact();
    let mut ranked = vec![];
    let order: &[usize] = if classic {
        &[4, 0, 2, 6, 8, 1, 3, 5, 7]
    } else {
        &[5, 6, 9, 10, 0, 3, 12, 15, 1, 2, 4, 7, 8, 11, 13, 14]
    };
    for &first in order.iter().filter(|&&m| b.legal(m)) {
        let (mut us, mut them) = (bits[b.turn()] as u16, bits[1 - b.turn()] as u16);
        let mut left = free;
        let mut id = 0;
        let mut pv = vec![];
        let mut score = 0;
        loop {
            let mut best = -32;
            let mut mv = 0;
            for &i in order {
                let bit = 1 << i;
                if left & bit == 0 || pv.is_empty() && i != first {
                    continue;
                }
                let v = -s.value(
                    them,
                    us | bit,
                    left ^ bit,
                    id + stride[i] * (1 + left.count_ones() as usize % 2),
                )?;
                if v > best {
                    best = v;
                    mv = i
                }
            }
            if pv.is_empty() {
                score = best
            }
            pv.push(mv);
            id += stride[mv] * (1 + left.count_ones() as usize % 2);
            left ^= 1 << mv;
            (us, them) = (them, us | (1 << mv));
            if left == 0 || s.masks.iter().any(|&m| m & !them == 0) {
                break;
            }
        }
        ranked.push((
            score,
            Line {
                score: i32::from(score.signum()) * WIN,
                pv,
            },
        ));
    }
    ranked.sort_by_key(|v| -v.0);
    ranked.truncate(l.pv.clamp(1, 361));
    let elapsed = start.elapsed();
    Some(Report {
        proof: tablebase::probe(b).or(Some(ranked[0].0.signum())),
        lines: ranked.into_iter().map(|v| v.1).collect(),
        depth: free.count_ones() as u8,
        nodes: s.nodes,
        nps: if elapsed.is_zero() {
            0
        } else {
            (s.nodes as f64 / elapsed.as_secs_f64().max(f64::MIN_POSITIVE)) as u64
        },
        ms: elapsed.as_millis() as u64,
        hashfull: 0,
    })
}
#[test]
fn four_ply_matches_independent_book() {
    let r = Rules::new(4, 4, 4).unwrap();
    let stop = AtomicBool::new(false);
    for moves in [
        [0, 5, 6, 9],
        [2, 5, 8, 10],
        [3, 4, 6, 12],
        [12, 7, 9, 10],
        [0, 1, 2, 3],
    ] {
        let b = Board::replay(r, &moves).unwrap();
        let result = solve(
            &b,
            Limits {
                ms: u64::MAX,
                ..Limits::default()
            },
            &stop,
        )
        .unwrap();
        assert_eq!(result.proof, tablebase::four(&b));
        for line in result.lines {
            let mut copy = b.clone();
            for mv in line.pv {
                copy.play(mv).unwrap()
            }
            assert_ne!(copy.result(), 0);
            assert_eq!(
                line.score,
                match copy.result() {
                    1 => WIN,
                    2 => -WIN,
                    _ => 0,
                }
            );
        }
    }
}
