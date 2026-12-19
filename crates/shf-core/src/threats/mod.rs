//! Bounded best-first proof-number search. Silence on failure is essential:
//! restricting the attacker's choices cannot disprove a win.
use crate::Board;
mod continuous;
mod forcing;
const MAX: u32 = 1_000_000;
struct Node {
    m: usize,
    p: u32,
    d: u32,
    children: Vec<Node>,
}
impl Node {
    fn new(m: usize) -> Self {
        Self {
            m,
            p: 1,
            d: 1,
            children: vec![],
        }
    }
    fn expand(&mut self, b: &mut Board, attack: bool, depth: u8) {
        if self.children.is_empty() {
            if b.result() != 0 || depth == 0 {
                let win = b.result() != 0 && b.result() != 3 && !attack;
                (self.p, self.d) = if win { (0, MAX) } else { (MAX, 0) };
                return;
            }
            let t = b.turn();
            // Win before blocking. With no immediate wins, a verified
            // fork is sufficient to settle the position.
            if let Some(m) = b
                .winning_moves(t)
                .next()
                .or_else(|| b.winning_moves(1 - t).next())
                .or_else(|| b.fork_moves(t).next())
            {
                self.children.push(Self::new(m));
                return;
            }
            let mut choices = vec![];
            if let Some(set) = b.fork_defenses() {
                for m in set.cells(b.size()) {
                    choices.push((b.patterns(m)[2], m));
                }
                if choices.is_empty() {
                    // All replies permit a winning fork. Keep a witness.
                    choices.push((0, b.fork_moves(1 - t).next().unwrap()));
                }
            } else if attack {
                for i in b.moves() {
                    if let Some(([_, _, x, _, _], [a, _])) = b.shape_scores(i) {
                        if x > 0 || b.creates_open(i) {
                            choices.push((a, i));
                        }
                    } else {
                        let [_, _, x, y, _] = b.patterns(i);
                        if x > 0 || b.creates_three(i) {
                            choices.push((x * 10 + y, i))
                        }
                    }
                }
            } else {
                // A quiet attack has no compulsory reply.
                choices.extend(b.moves().map(|i| (0, i)));
            }
            choices.sort_unstable_by(|a, b| b.cmp(a));
            self.children = choices.into_iter().map(|(_, i)| Self::new(i)).collect();
            if self.children.is_empty() {
                self.p = MAX;
                self.d = 0;
                return;
            }
        } else {
            let child = self
                .children
                .iter_mut()
                .min_by_key(|c| if attack { c.p } else { c.d })
                .unwrap();
            b.play(child.m).unwrap();
            child.expand(b, !attack, depth - 1);
            b.undo();
        }
        let (mut p, mut d) = (MAX, 0u32);
        for c in &self.children {
            let (a, z) = if attack { (c.p, c.d) } else { (c.d, c.p) };
            p = p.min(a);
            d = (d + z).min(MAX);
        }
        (self.p, self.d) = if attack { (p, d) } else { (d, p) };
    }
}
pub fn prove(b: &mut Board, limit: u64, mut tick: impl FnMut() -> bool) -> Option<Vec<usize>> {
    let mut remaining = limit / 2;
    for attacks in [2, 4, 7] {
        let mut step = || {
            if remaining == 0 {
                return false;
            }
            remaining -= 1;
            tick()
        };
        if let Some(pv) = continuous::win(b, attacks, &mut step) {
            return Some(pv);
        }
    }
    let mut budget = limit / 2;
    if b.r.k >= 4 {
        let reserved = budget / 3;
        for depth in [2, 3, 5] {
            if let Some(pv) = forcing::attack(b, depth, &mut || {
                if budget <= reserved {
                    return false;
                }
                budget -= 1;
                tick()
            }) {
                return Some(pv);
            }
        }
    }
    let mut root = Node::new(0);
    for _ in 0..budget {
        if !tick() {
            return None;
        }
        root.expand(b, true, 13);
        if root.p == 0 {
            let mut pv = vec![];
            let mut n = &root;
            while let Some(c) = n.children.iter().find(|c| c.p == 0) {
                pv.push(c.m);
                n = c;
            }
            return Some(pv);
        }
        if root.d == 0 {
            break;
        }
    }
    None
}

/// The independent opening verifier checks every possible first reply to
/// center and recurses through all defenses that avert an immediate finish.
/// Later calls reconstruct a forcing line within the decreasing ply bound.
pub(crate) fn opening(b: &mut Board, mut tick: impl FnMut() -> bool) -> Option<Vec<usize>> {
    let (w, _, k) = b.rules().dimensions();
    if b.turn() != 0 || !b.rules().winning_opening() {
        return None;
    }
    let center = w / 2 * w + w / 2;
    if b.ply() == 0 {
        return tick().then(|| vec![center]);
    }
    if b.cell(center) != 1 || b.ply() > 10 {
        return None;
    }
    let max = if k <= 3 {
        0
    } else {
        4u8.saturating_sub(b.ply() as u8 / 2)
    };
    (max.min(2)..=max).find_map(|d| forcing::attack(b, d, &mut tick))
}

/// Search for a concrete refutation of a proposed move. A timeout or
/// incomplete attack says nothing about its safety.
pub(crate) fn refuted(b: &mut Board, m: usize, mut tick: impl FnMut() -> bool) -> bool {
    b.play(m).unwrap();
    let loses = b.result() == 0 && forcing::attack(b, 3, &mut tick).is_some();
    b.undo();
    loses
}
