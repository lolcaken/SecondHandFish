use crate::*;
use std::sync::LazyLock;
fn index(b: &Board) -> usize {
    let [x, o] = b.compact();
    (x | o << 9) as usize
}
fn fill(b: &mut Board, t: &mut [i8]) -> i8 {
    let id = index(b);
    if t[id] != 2 {
        return t[id];
    }
    let mut v = match b.result() {
        3 => 0,
        _ => -1,
    };
    for i in 0..9 {
        if b.legal(i) {
            b.play(i).unwrap();
            v = v.max(-fill(b, t));
            b.undo()
        }
    }
    t[id] = v;
    v
}
pub static TABLE: LazyLock<Vec<i8>> = LazyLock::new(|| {
    let mut t = vec![2; 1 << 18];
    fill(&mut Board::new(Rules::new(3, 3, 3).unwrap()), &mut t);
    t
});
pub fn probe(b: &Board) -> Option<i8> {
    b.rules().classic().then(|| TABLE[index(b)])
}
pub(crate) fn line(b: &mut Board, nodes: &mut u64) -> Vec<usize> {
    let mut pv = vec![];
    while b.result() == 0 {
        *nodes += 1;
        let v = probe(b).unwrap();
        for i in [4, 0, 2, 6, 8, 1, 3, 5, 7] {
            if b.legal(i) {
                b.play(i).unwrap();
                *nodes += 1;
                if probe(b) == Some(-v) {
                    pv.push(i);
                    break;
                }
                b.undo()
            }
        }
    }
    for _ in &pv {
        b.undo()
    }
    pv
}

static FOUR: LazyLock<Vec<(u32, i8)>> = LazyLock::new(|| {
    let mut a = include_bytes!("../../../../tablebases/four.bin")
        .chunks_exact(5)
        .map(|s| (u32::from_le_bytes(s[..4].try_into().unwrap()), s[4] as i8))
        .collect::<Vec<_>>();
    a.sort_unstable();
    a
});
pub fn four(b: &Board) -> Option<i8> {
    if b.r.dimensions() != (4, 4, 4) || b.ply() > 4 {
        return None;
    }
    let id = (0..16)
        .rev()
        .fold(0u32, |v, i| v * 3 + u32::from(b.cell(i)));
    FOUR.binary_search_by_key(&id, |v| v.0)
        .ok()
        .map(|i| FOUR[i].1)
}
