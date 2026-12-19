//! Independent check of the center strategy, without the engine's threat
//! counters, bitboards, shape lookup, transposition table or pruning code.
use shf_core::{Board, Limits, Rules, search};
use std::sync::atomic::AtomicBool;

fn windows(n: usize, k: usize) -> Vec<Vec<usize>> {
    let mut lines = vec![];
    for y in 0..n {
        for x in 0..n {
            for (dx, dy) in [(1, 0), (0, 1), (1, 1), (-1, 1)] {
                let mut cells = vec![];
                for j in 0..k as i32 {
                    let col = x as i32 + dx * j;
                    let row = y as i32 + dy * j;
                    if (0..n as i32).contains(&col) && (0..n as i32).contains(&row) {
                        cells.push(row as usize * n + col as usize);
                    }
                }
                if cells.len() == k {
                    lines.push(cells);
                }
            }
        }
    }
    lines
}

fn check(b: &mut Board, lines: &[Vec<usize>], stats: &mut [u64; 3]) {
    assert!(b.ply() <= 10 && b.result() == 0, "{:?}", b.rules());
    let report = search(
        b,
        Limits {
            ms: 0,
            nodes: 512,
            ..Limits::default()
        },
        &AtomicBool::new(false),
        |_| {},
    );
    assert_eq!(
        report.proof,
        Some(1),
        "{:?} ply {} last {:?}",
        b.rules(),
        b.ply(),
        b.last()
    );
    stats[0] += 1;
    stats[1] = stats[1].max(report.nodes);
    let chosen = report.lines[0].pv[0];
    b.play(chosen).unwrap();
    if b.ply() == 1 {
        for m in 0..b.size() {
            if m != chosen {
                b.play(m).unwrap();
                check(b, lines, stats);
                b.undo();
            }
        }
        b.undo();
        return;
    }
    if b.result() == 1 {
        assert!(
            lines
                .iter()
                .any(|line| line.iter().all(|&i| b.cell(i) == 1))
        );
        b.undo();
        return;
    }
    assert_eq!(b.result(), 0);
    // A reply can save the game by winning, by blocking a one-move
    // finish, by interfering with a fork, or by making a counter-threat.
    let mut win = None;
    let mut fork = None;
    let mut other_end = vec![None; b.size()];
    let mut replies = vec![];
    for line in lines {
        let mut gaps = [0; 2];
        let mut free = 0;
        let mut x = 0;
        let mut o = 0;
        for &i in line {
            match b.cell(i) {
                1 => x += 1,
                2 => o += 1,
                _ => {
                    if free < 2 {
                        gaps[free] = i;
                    }
                    free += 1;
                }
            }
        }
        assert_ne!(x, line.len());
        assert!(!(x == 0 && free <= 1), "O can win");
        if o == 0 && free == 1 {
            win = Some(gaps[0]);
        }
        if free == 2 {
            if x == 0 {
                replies.extend(gaps);
            }
            if o == 0 {
                for [a, z] in [gaps, [gaps[1], gaps[0]]] {
                    if let Some(endpoint) = other_end[a]
                        && endpoint != z
                    {
                        fork = Some([a, z, endpoint]);
                    }
                    other_end[a] = Some(z);
                }
            }
        }
    }
    if let Some(m) = win {
        replies = vec![m];
    } else {
        // Any other quiet reply leaves both lines through the fork
        // intact, so X forks and wins even after one endpoint is covered.
        replies.extend(fork.expect("missing forcing continuation"));
        replies.sort_unstable();
        replies.dedup();
    }
    stats[2] += replies.len() as u64;
    for m in replies {
        b.play(m).unwrap();
        check(b, lines, stats);
        b.undo();
    }
    b.undo();
}

#[test]
fn center_forces_win() {
    let mut stats = [0; 3];
    for k in [3, 4] {
        let min = if k == 3 { 4 } else { 6 };
        let max = if cfg!(debug_assertions) {
            7
        } else {
            shf_core::MAX_SIDE
        };
        for n in min..=max {
            let mut b = Board::new(Rules::new(n, n, k).unwrap());
            check(&mut b, &windows(n, k), &mut stats);
        }
    }
    println!(
        "{} X decisions, peak {} probes, {} later defenses",
        stats[0], stats[1], stats[2]
    );
}
