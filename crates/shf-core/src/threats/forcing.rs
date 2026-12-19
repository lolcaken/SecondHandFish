//! Depth-first threat search. Attackers may choose a subset of moves.
//! Every defense that could avoid defeat must be refuted.
use crate::Board;

pub(super) fn attack(
    b: &mut Board,
    remaining: u8,
    tick: &mut impl FnMut() -> bool,
) -> Option<Vec<usize>> {
    if !tick() {
        return None;
    }
    let t = b.turn();
    if let Some(m) = b.winning_moves(t).next() {
        return Some(vec![m]);
    }
    let block = b.winning_moves(1 - t).next();
    if block.is_none() {
        let fork = b.fork_moves(t).next();
        if let Some(m) = fork {
            b.play(m).unwrap();
            let mut pv = vec![m];
            pv.extend(b.winning_moves(t).take(2));
            b.undo();
            return Some(pv);
        }
    }
    if remaining == 0 {
        return None;
    }
    let mut moves = Vec::new();
    let mut add = |m| {
        if b.r.k >= 6 {
            // A move in a K-3 window can set up a fork on the next turn.
            // defend() checks the actual endpoints before accepting a line.
            let [_, _, x, _, c] = b.long_patterns(m);
            if x > 0 || b.creates_three(m) {
                moves.push((x * 10000 + c, m));
            }
        } else if let Some(([_, _, x, _, c], [a, z])) = b.shape_scores(m)
            && (x > 0 || b.creates_open(m))
        {
            moves.push((a * 16 + z.min(120) + c, m));
        }
    };
    if let Some(m) = block {
        add(m);
    } else if let Some(set) = b.fork_defenses() {
        set.cells(b.size()).for_each(add);
    } else if b.size() > 36 {
        b.nearby_moves().for_each(add);
    } else {
        b.moves().for_each(add);
    }
    moves.sort_unstable_by(|a, b| b.cmp(a));
    for (_, m) in moves {
        if !tick() {
            return None;
        }
        b.play(m).unwrap();
        let win = defend(b, remaining - 1, tick);
        b.undo();
        if let Some(mut line) = win {
            line.insert(0, m);
            return Some(line);
        }
    }
    None
}

fn defend(b: &mut Board, remaining: u8, tick: &mut impl FnMut() -> bool) -> Option<Vec<usize>> {
    let t = b.turn();
    if b.result() != 0 || b.winning_moves(t).next().is_some() {
        return None;
    }
    let mut longest = vec![];
    let mut check = |b: &mut Board, m| {
        b.play(m).unwrap();
        let tail = if b.result() == 0 {
            attack(b, remaining, tick)
        } else {
            None
        };
        b.undo();
        let tail = tail?;
        if tail.len() + 1 > longest.len() {
            longest.clear();
            longest.push(m);
            longest.extend(tail);
        }
        Some(())
    };
    let block = b.winning_moves(1 - t).next();
    if let Some(m) = block {
        check(b, m)?;
    } else {
        let set = b.fork_defenses()?;
        if set.cells(b.size()).next().is_none() {
            let witness = b.fork_moves(1 - t).next()?;
            check(b, witness)?;
        } else {
            for m in set.cells(b.size()) {
                check(b, m)?;
            }
        }
    }
    Some(longest)
}
