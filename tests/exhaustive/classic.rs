use shf_core::*;
use std::collections::HashSet;
fn visit(b: &mut Board, seen: &mut HashSet<[u128; 2]>) {
    if !seen.insert(b.compact()) {
        return;
    }
    let mut a = std::array::from_fn(|i| b.cell(i));
    let v = shf_reference::solve(&mut a, 1 + b.turn() as u8);
    assert_eq!(tablebase::probe(b), Some(v));
    let r = search(
        b,
        Limits::default(),
        &std::sync::atomic::AtomicBool::new(false),
        |_| {},
    );
    assert_eq!(r.proof, Some(v));
    if b.result() == 0 {
        let i = r.lines[0].pv[0];
        b.play(i).unwrap();
        assert_eq!(tablebase::probe(b), Some(-v));
        b.undo()
    }
    for i in 0..9 {
        if b.legal(i) {
            b.play(i).unwrap();
            visit(b, seen);
            b.undo()
        }
    }
}
#[test]
fn all_positions() {
    let mut b = Board::new(Rules::new(3, 3, 3).unwrap());
    let mut seen = HashSet::new();
    visit(&mut b, &mut seen);
    assert_eq!(seen.len(), 5478);
    assert_eq!(b.perft(9), 127872);
}
#[test]
fn image_matches_generator() {
    let bytes = include_bytes!("../../tablebases/classic.bin");
    assert!(
        bytes
            .iter()
            .copied()
            .eq(tablebase::TABLE.iter().map(|&i| i as u8))
    );
}
#[test]
fn four_opening() {
    let b = Board::new(Rules::new(4, 4, 4).unwrap());
    assert_eq!(tablebase::four(&b), Some(0));
    if !cfg!(debug_assertions) {
        assert_eq!(
            shf_reference::four_book(),
            include_bytes!("../../tablebases/four.bin").as_slice()
        );
        let r = search(
            &b,
            Limits {
                depth: 16,
                ms: u64::MAX,
                exact: true,
                ..Limits::default()
            },
            &std::sync::atomic::AtomicBool::new(false),
            |_| {},
        );
        assert_eq!(r.proof, Some(0));
        assert_eq!(r.depth, 16);
    }
}
