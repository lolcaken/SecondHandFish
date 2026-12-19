use crate::*;
use serde::Serialize;
use std::sync::atomic::AtomicBool;
#[derive(Serialize, Debug)]
pub struct Review {
    pub label: &'static str,
    pub reason: &'static str,
    pub best: usize,
    pub exact: bool,
}
/// Grade the played move using a single common-depth root iteration.
pub fn review(after: &Board) -> Option<Review> {
    let played = after.last()?;
    let mut before = after.clone();
    before.undo();
    if before.rules().winning_opening() && before.turn() == 0 {
        let mut probes = 512;
        if let Some(line) = crate::threats::opening(&mut before, || {
            probes -= 1;
            probes >= 0
        }) && line[0] == played
        {
            return Some(Review {
                label: "Best",
                reason: "This move forces a win against every reply.",
                best: played,
                exact: true,
            });
        }
    }
    let mut r = search(
        &before,
        Limits {
            pv: before.size(),
            exact: before.ply() >= 4 || tablebase::four(&before).is_none(),
            depth: 3,
            ms: 250,
            nodes: if before.rules().dimensions() == (4, 4, 4) {
                u64::MAX
            } else {
                25000
            },
            mb: 1,
            ..Limits::default()
        },
        &AtomicBool::new(false),
        |_| {},
    );
    if r.depth == 0 {
        return None;
    }
    let best = r.lines[0].pv[0];
    let exact = before.rules().classic()
        || (before.rules().dimensions() == (4, 4, 4) && r.depth as usize == 16 - before.ply())
        || (before.ply() < 4 && tablebase::four(&before).is_some());
    let v = r.lines[0].score;
    let only = r.lines.get(1).is_some_and(|line| line.score < v);
    let s = r.lines.drain(..).find(|line| line.pv[0] == played)?.score;
    let (label, reason) = if s == v {
        if v > 500000 && only && after.result() == 0 && before.patterns(played)[1] == 0 {
            (
                "Brilliant",
                "Found the only winning continuation without an immediate win or forced block.",
            )
        } else if only && v >= 0 {
            ("Great", "Found the only top move.")
        } else if exact && v == 0 && played != best && after.result() == 0 {
            (
                "Okay",
                "Preserved the draw. Several moves were equally good.",
            )
        } else if v < -500000 {
            ("Best", "The position was already losing.")
        } else {
            ("Best", "Matched the top engine choice.")
        }
    } else if s < -500000 && v >= 0 {
        ("Blunder", "Allowed a loss from a playable position.")
    } else if v > 500000 && s <= 500000 {
        ("Miss", "Passed up a winning continuation.")
    } else if v - s >= 1500 {
        ("Mistake", "Gave up a major tactical advantage.")
    } else if v - s > 150 {
        ("Inaccuracy", "A stronger continuation was available.")
    } else if v - s > 35 {
        ("Okay", "A playable move with a small concession.")
    } else {
        ("Excellent", "Close to the top evaluation.")
    };
    Some(Review {
        label,
        reason,
        best,
        exact,
    })
}
