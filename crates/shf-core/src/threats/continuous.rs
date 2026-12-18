use crate::Board;

/// Search continuous fours. Each attacking move must create an immediate
/// threat, and the defender's counter-win takes precedence over blocking.
pub(super) fn win(
    board: &mut Board,
    attacks: u8,
    step: &mut impl FnMut() -> bool,
) -> Option<Vec<usize>> {
    if attacks == 0 || !step() {
        return None;
    }
    let attacker = board.turn();
    if let Some(m) = board.winning_moves(attacker).next() {
        return Some(vec![m]);
    }
    let (must_block, double_threat) = {
        let mut opposing = board.winning_moves(1 - attacker);
        (opposing.next(), opposing.next().is_some())
    };
    if double_threat {
        return None;
    }
    let mut candidates = Vec::new();
    for m in board.moves() {
        if must_block.is_some_and(|block| m != block) || !board.near(m) {
            continue;
        }
        let [_, _, endpoints, opposing_endpoints, center] = board.patterns(m);
        if endpoints > 0 {
            candidates.push((endpoints, opposing_endpoints, center, m));
        }
    }
    candidates.sort_unstable_by(|a, b| b.cmp(a));
    for (_, _, _, m) in candidates {
        if !step() {
            return None;
        }
        board.play(m).unwrap();
        let result = if board.result() != 0 || board.winning_moves(1 - attacker).next().is_some() {
            None
        } else {
            let endpoints = {
                let mut threats = board.winning_moves(attacker);
                (threats.next(), threats.next())
            };
            match endpoints {
                (Some(block), Some(other)) => Some(vec![m, block, other]),
                (Some(block), None) => {
                    board.play(block).unwrap();
                    let tail = if board.result() == 0 {
                        win(board, attacks - 1, step)
                    } else {
                        None
                    };
                    board.undo();
                    tail.map(|tail| [vec![m, block], tail].concat())
                }
                _ => None,
            }
        };
        board.undo();
        if result.is_some() {
            return result;
        }
    }
    None
}
