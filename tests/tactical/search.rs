use shf_core::*;
use std::sync::atomic::AtomicBool;
fn solve(b: &Board, t: usize) -> Report {
    search(
        b,
        Limits {
            depth: 5,
            threads: t,
            ms: 10000,
            mb: 1,
            ..Limits::default()
        },
        &AtomicBool::new(false),
        |_| {},
    )
}
#[test]
fn tactical() {
    let r = Rules::new(15, 15, 5).unwrap();
    for (m, targets) in [
        (vec![0, 15, 1, 16, 3, 17, 4, 25], vec![2]),
        (vec![15, 0, 16, 1, 17, 3, 25, 4], vec![2]),
        (vec![112, 96, 111, 80, 113, 82], vec![110, 114]),
    ] {
        let b = Board::replay(r, &m).unwrap();
        let result = solve(&b, 1);
        assert!(targets.contains(&result.lines[0].pv[0]), "{result:?}");
        if m.len() == 6 {
            assert_eq!(result.proof, Some(1))
        }
    }
}
#[test]
fn concurrency_and_symmetry() {
    let r = Rules::new(4, 4, 4).unwrap();
    let b = Board::replay(r, &[0, 5, 1, 6, 2, 13]).unwrap();
    for t in [1, 2, 3] {
        let s = solve(&b, t);
        assert_eq!(s.lines[0].pv[0], 3);
        assert_eq!(s.proof, Some(1))
    }
    let c = Board::replay(r, &[3, 6, 2, 5, 1, 14]).unwrap();
    assert_eq!(solve(&c, 2).lines[0].pv[0], 0);
}
#[test]
fn cancel() {
    let b = Board::new(Rules::new(5, 5, 4).unwrap());
    let stop = AtomicBool::new(false);
    let r = search(&b, Limits::default(), &stop, |_| {
        stop.store(true, std::sync::atomic::Ordering::Relaxed)
    });
    assert_eq!(r.depth, 1);
}
#[test]
fn annotations() {
    let r = Rules::new(3, 3, 3).unwrap();
    let b = Board::replay(r, &[0, 4, 8, 6]).unwrap();
    assert_eq!(review(&b).unwrap().label, "Blunder");
    let b = Board::replay(r, &[0, 4, 8, 6, 2]).unwrap();
    assert_eq!(review(&b).unwrap().label, "Great");
}
#[test]
fn budget() {
    let b = Board::new(Rules::new(10, 10, 5).unwrap());
    for threads in [1, 2, 5] {
        let r = search(
            &b,
            Limits {
                threads,
                nodes: 100,
                depth: 10,
                mb: 1,
                ..Limits::default()
            },
            &AtomicBool::new(false),
            |_| {},
        );
        assert!(r.nodes <= 100);
        assert!(b.legal(r.lines[0].pv[0]));
        assert!(r.proof.is_none());
    }
}
