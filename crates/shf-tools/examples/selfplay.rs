//! Two concurrent games, one thread per search. Link the unmodified SHF release library.
use shf_core::{Board, Limits, Rules, search};
use std::{
    env,
    io::{self, Write},
    sync::{Mutex, atomic::AtomicBool},
    time::Instant,
};
fn play(w: usize, k: usize, opening: usize, budget: u64, pv: usize) {
    let r = Rules::new(w, w, k).unwrap();
    let mut b = Board::new(r);
    let limit = Limits {
        depth: 120,
        nodes: budget,
        ms: u64::MAX,
        mb: 1,
        threads: 1,
        pv,
        ..Limits::default()
    };
    let stop = AtomicBool::new(false);
    let mut moves = vec![];
    if opening > 0 {
        let middle = w / 2 * (w + 1);
        // Prescribed X at the center and a different O reply in each start.
        let (dx, dy) = [
            (1, 0),
            (1, 1),
            (-2, 0),
            (1, -2),
            (-2, -2),
            (-3, 0),
            (3, 1),
            (-2, 3),
            (4, 4),
        ][opening - 1];
        let reply = (middle as isize + dx + dy * w as isize) as usize;
        for m in [middle, reply] {
            b.play(m).unwrap();
            moves.push(m);
        }
    }
    let mut nodes = 0u64;
    let mut depth = 0u64;
    let mut unsearched = 0;
    let mut proven = 0;
    let now = Instant::now();
    while b.result() == 0 {
        let a = search(&b, limit, &stop, |_| {});
        let m = a.lines[0].pv[0];
        assert!(b.legal(m));
        nodes += a.nodes;
        depth += u64::from(a.depth);
        unsearched += usize::from(a.depth == 0 && a.proof.is_none());
        proven += usize::from(a.proof.is_some());
        b.play(m).unwrap();
        moves.push(m);
    }
    let elapsed = now.elapsed().as_millis();
    let winner = ["", "X", "O", "Draw"][b.result() as usize];
    let line = moves
        .iter()
        .map(|i| r.name(*i))
        .collect::<Vec<_>>()
        .join(" ");
    let row = format!(
        "{w},{k},{opening},{budget},{pv},{winner},{},{nodes},{depth},{proven},{unsearched},{elapsed},{line}",
        moves.len()
    );
    let mut out = io::stdout().lock();
    writeln!(out, "{row}").unwrap();
    out.flush().unwrap();
}
fn main() {
    let a: Vec<_> = env::args().collect();
    assert!(
        a.len() >= 6,
        "usage: selfplay NODES PV FIRST_OPENING END_EXCLUSIVE SIZE..."
    );
    let nodes = a[1].parse().unwrap();
    let pv = a[2].parse().unwrap();
    let first: usize = a[3].parse().unwrap();
    let end: usize = a[4].parse().unwrap();
    let mut games = vec![];
    for op in first..end {
        for k in 2..=10 {
            for size in &a[5..] {
                let n: usize = size.parse().unwrap();
                assert!(first < end && end <= 10 && (end == 1 || n >= 10));
                if n >= k {
                    games.push((n, k, op));
                }
            }
        }
    }
    let todo = Mutex::new(games);
    println!(
        "size,k,opening,node_cap,multipv,winner,plies,nodes,depth_sum,proof_moves,no_iteration_or_proof,elapsed_ms,moves"
    );
    std::thread::scope(|scope| {
        for _ in 0..2 {
            scope.spawn(|| {
                loop {
                    let next = todo.lock().unwrap().pop();
                    if let Some((n, k, op)) = next {
                        play(n, k, op, nodes, pv)
                    } else {
                        break;
                    }
                }
            });
        }
    });
}
