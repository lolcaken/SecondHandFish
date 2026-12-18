//! Bounded best-first proof-number search. Silence on failure is essential:
//! restricting the attacker's choices cannot disprove a win.
use crate::Board;
mod continuous;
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
            let mut choices = vec![];
            let mut block = None;
            for i in b.moves() {
                let [a, z, x, y, _] = b.patterns(i);
                if a > 0 {
                    self.children.push(Self::new(i));
                    return;
                }
                if z > 0 {
                    block = Some(i)
                }
                if !attack || x > 0 || b.creates_three(i) {
                    choices.push((x * 10 + y, i))
                }
            }
            // A defender facing mate in one can only survive by blocking.
            if let Some(i) = block {
                self.children.push(Self::new(i));
                return;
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
    let mut root = Node::new(0);
    for _ in 0..limit / 2 {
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
