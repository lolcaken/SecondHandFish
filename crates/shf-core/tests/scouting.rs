use shf_core::*;
use std::sync::atomic::AtomicBool;

fn analyze(b: &Board, depth: u8, pv: usize, threads: usize) -> Report {
    search(
        b,
        Limits {
            depth,
            pv,
            threads,
            exact: true,
            mb: 1,
            ms: u64::MAX,
            ..Limits::default()
        },
        &AtomicBool::new(false),
        |_| {},
    )
}

#[test]
fn stripes_preserve_top_k_values() {
    // All-moves MultiPV never prunes a root sibling.
    let board = Board::replay(Rules::new(5, 5, 4).unwrap(), &[0, 6, 8, 7]).unwrap();
    let all = analyze(&board, 3, board.size(), 1);
    let top: Vec<_> = all.lines.iter().take(3).map(|v| v.score).collect();
    for workers in [1, 2, 4] {
        let scout = analyze(&board, 3, 3, workers);
        assert_eq!(scout.lines.iter().map(|v| v.score).collect::<Vec<_>>(), top);
        for line in scout.lines {
            assert!(
                all.lines
                    .iter()
                    .any(|v| v.pv[0] == line.pv[0] && v.score == line.score)
            )
        }
    }
}

#[test]
fn reflected_variations_include_replies() {
    let board = Board::new(Rules::new(5, 5, 4).unwrap());
    let result = analyze(&board, 2, 25, 1);
    assert_eq!(result.lines.len(), 25);
    for line in result.lines {
        assert_eq!(line.pv.len(), 2);
        Board::replay(board.rules(), &line.pv).unwrap();
    }
}

#[test]
fn one_ply_recognizes_only_block() {
    let r = Rules::new(19, 19, 5).unwrap();
    let board = Board::replay(r, &[181, 0, 180, 1, 179, 3, 117, 4]).unwrap();
    let result = analyze(&board, 1, 3, 1);
    assert_eq!(result.lines[0].pv[0], 2);
    assert!(result.lines[1].score < -500_000);
}
