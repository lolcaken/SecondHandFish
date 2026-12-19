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

#[test]
fn wide_board_only_fork_defenses_and_counter_win() {
    let r = Rules::new(32, 32, 5).unwrap();
    // O can build an open four on row 31. Guard either end, even at zero ms.
    let moves = [0, 985, 100, 986, 234, 987];
    let limits = Limits {
        pv: 1,
        ms: 0,
        ..Limits::default()
    };
    let stop = AtomicBool::new(false);
    let b = Board::replay(r, &moves).unwrap();
    let line = search(&b, limits, &stop, |_| {}).lines.remove(0);
    assert!([984, 988].contains(&line.pv[0]));
    let b = Board::replay(r, &[0, 985, 1, 986, 2, 987, 3, 471]).unwrap();
    assert_eq!(search(&b, limits, &stop, |_| {}).lines[0].pv[0], 4);
}

#[test]
fn long_targets_win_or_block_in_the_last_word() {
    let stop = AtomicBool::new(false);
    for k in 6..=10 {
        let rules = Rules::new(32, 32, k).unwrap();
        let mut b = Board::new(rules);
        let hole = 1021;
        for m in (1024 - k..1024).filter(|&m| m != hole) {
            b.play(m).unwrap();
            if b.ply() == 2 * k - 3 {
                for ms in [0, 5000] {
                    let r = search(
                        &b,
                        Limits {
                            ms,
                            nodes: 512,
                            mb: 1,
                            ..Limits::default()
                        },
                        &stop,
                        |_| {},
                    );
                    assert_eq!(r.lines[0].pv[0], hole, "K={k}");
                }
            }
            b.play(3 * b.ply()).unwrap();
        }
        let r = search(
            &b,
            Limits {
                ms: 0,
                ..Limits::default()
            },
            &stop,
            |_| {},
        );
        assert_eq!(r.proof, Some(1));
        assert_eq!(r.lines[0].pv, vec![hole]);
        b.play(hole).unwrap();
        assert_eq!(b.winning_cells().len(), k);
    }
}

#[test]
fn blocked_draw_and_two_ended_threat() {
    let mut b = Board::replay(Rules::new(10, 1, 10).unwrap(), &[0, 9]).unwrap();
    assert!(b.dead_draw());
    let r = solve(&b, 1);
    assert_eq!(r.proof, Some(0));
    assert!(b.legal(r.lines[0].pv[0]));
    b.undo();
    assert!(!b.dead_draw());
    let b = Board::replay(
        Rules::new(10, 10, 6).unwrap(),
        &[2, 90, 3, 81, 4, 72, 5, 63, 6],
    )
    .unwrap();
    let r = solve(&b, 1);
    assert_eq!(r.proof, Some(-1));
    assert_eq!(r.lines[0].pv, vec![1, 7]);
    assert_eq!(r.lines[1].pv, vec![7, 1]);
}

#[test]
fn verified_opening_gets_exact_review() {
    for k in 2..=4 {
        let b = Board::replay(Rules::new(19, 19, k).unwrap(), &[180]).unwrap();
        let grade = review(&b).unwrap();
        assert!(grade.exact);
        assert_eq!(grade.label, "Best");
        let r = search(
            &b,
            Limits {
                ms: 0,
                ..Limits::default()
            },
            &AtomicBool::new(false),
            |_| {},
        );
        assert_eq!(r.proof, Some(-1));
    }
}
