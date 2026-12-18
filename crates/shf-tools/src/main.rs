#![forbid(unsafe_code)]
use shf_core::*;
use std::{
    io::Write,
    process::{Command, Stdio},
    sync::atomic::AtomicBool,
    time::Instant,
};

fn baseline(b: &mut Board, d: u8, mut a: i32, z: i32, prune: bool) -> (i32, usize) {
    if b.result() != 0 {
        return (if b.result() == 3 { 0 } else { -WIN }, 0);
    }
    if d == 0 {
        return (b.eval(), 0);
    }
    let mut best = (i32::MIN, 0);
    for i in 0..b.size() {
        if b.legal(i) {
            b.play(i).unwrap();
            let v = -baseline(b, d - 1, -z, -a, prune).0;
            b.undo();
            if v > best.0 {
                best = (v, i)
            }
            if prune {
                a = a.max(v);
                if a >= z {
                    break;
                }
            }
        }
    }
    best
}
fn reference(b: &Board) -> usize {
    let mut cells = std::array::from_fn(|i| b.cell(i));
    b.moves()
        .max_by_key(|&m| {
            cells[m] = 1 + b.turn() as u8;
            let v = -shf_reference::solve(&mut cells, 2 - b.turn() as u8);
            cells[m] = 0;
            v
        })
        .unwrap()
}
fn external(path: &str, b: &Board, log: &[usize]) -> usize {
    let mut child = Command::new(path)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .spawn()
        .unwrap();
    let moves = log
        .iter()
        .map(|&m| b.rules().name(m))
        .collect::<Vec<_>>()
        .join(" ");
    writeln!(
        child.stdin.take().unwrap(),
        "position 5 5 4 moves {moves}\ngo nodes 2500 depth 5 movetime 60000 hash 1"
    )
    .unwrap();
    let out = String::from_utf8(child.wait_with_output().unwrap().stdout).unwrap();
    b.rules()
        .index(out.split_whitespace().last().unwrap())
        .unwrap()
}
fn engine(b: &Board, w: i32) -> Report {
    search(
        b,
        Limits {
            nodes: 2500,
            ms: 60000,
            depth: 5,
            mb: 1,
            weight: w,
            ..Limits::default()
        },
        &AtomicBool::new(false),
        |_| {},
    )
}
fn draw(seed: &mut u64, n: usize) -> usize {
    *seed = seed.wrapping_mul(6364136223846793005).wrapping_add(1);
    (*seed >> 32) as usize % n
}
fn series(name: &str, w: i32, path: &str) -> i32 {
    let (width, k) = if name == "reference" { (3, 3) } else { (5, 4) };
    let r = Rules::new(width, width, k).unwrap();
    let mut seed = 2026;
    let mut results = [0i32; 3];
    let mut nodes = 0;
    let mut depth = 0;
    let mut moves = 0;
    let mut seconds = 0.;
    for _ in 0..10 {
        let a = draw(&mut seed, width * width);
        let b = (a + 1 + draw(&mut seed, width * width - 1)) % (width * width);
        for side in 0..2 {
            let mut log = vec![a, b];
            let mut b = Board::replay(r, &log).unwrap();
            while b.result() == 0 {
                let i = if b.turn() == side {
                    let t = Instant::now();
                    let res = engine(&b, w);
                    seconds += t.elapsed().as_secs_f64();
                    depth += res.depth as usize;
                    moves += 1;
                    nodes += res.nodes;
                    res.lines[0].pv[0]
                } else {
                    match name {
                        "random" => b.moves().nth(draw(&mut seed, b.moves().count())).unwrap(),
                        "greedy" => baseline(&mut b, 1, -WIN, WIN, false).1,
                        "minimax" => baseline(&mut b, 2, -WIN, WIN, false).1,
                        "alpha-beta" => baseline(&mut b, 3, -WIN, WIN, true).1,
                        "reference" => reference(&b),
                        "previous" => external(path, &b, &log),
                        _ => engine(&b, 12).lines[0].pv[0],
                    }
                };
                log.push(i);
                b.play(i).unwrap();
            }
            results[if b.result() == 3 {
                1
            } else if b.result() as usize == side + 1 {
                0
            } else {
                2
            }] += 1;
        }
    }
    let [wins, draws, losses] = results;
    let n = 20.;
    let p = (wins as f64 + 0.5 * draws as f64) / n;
    let z = 1.96;
    let center = (p + z * z / (2. * n)) / (1. + z * z / n);
    let radius = z * (p * (1. - p) / n + z * z / (4. * n * n)).sqrt() / (1. + z * z / n);
    let elo = |p: f64| {
        if p <= 1e-10 {
            f64::NEG_INFINITY
        } else if p >= 1. - 1e-10 {
            f64::INFINITY
        } else {
            400. * (p / (1. - p)).log10()
        }
    };
    println!(
        "{name} w={w} {wins}/{draws}/{losses} Elo={:.0} [{:.0},{:.0}] depth={:.2} nodes={nodes} nps={:.0} seconds={seconds:.3}",
        elo(p),
        elo(center - radius),
        elo(center + radius),
        depth as f64 / moves as f64,
        nodes as f64 / seconds
    );
    wins - losses
}
fn main() {
    std::fs::write(
        "tablebases/classic.bin",
        tablebase::TABLE
            .iter()
            .map(|&v| v as u8)
            .collect::<Vec<_>>(),
    )
    .unwrap();
    let r = Rules::new(15, 15, 5).unwrap();
    let mut passed = 0;
    for (log, options) in [
        (vec![0, 15, 1, 16, 3, 17, 4, 25], vec![2]),
        (vec![15, 0, 16, 1, 17, 3, 25, 4], vec![2]),
        (vec![112, 96, 111, 80, 113, 82], vec![110, 114]),
    ] {
        for flip in [false, true] {
            let map = |i: usize| if flip { 224 - i } else { i };
            let b = Board::replay(r, &log.iter().copied().map(map).collect::<Vec<_>>()).unwrap();
            if options.contains(&map(engine(&b, 12).lines[0].pv[0])) {
                passed += 1
            }
        }
    }
    println!("Tactical {passed}/6");
    assert_eq!(passed, 6);
    for name in ["random", "greedy", "minimax", "alpha-beta", "reference"] {
        let score = series(name, 12, "");
        if name == "random" || name == "reference" {
            assert!(score >= 0)
        }
    }
    let mut best = (0, 12);
    for w in [4, 20, 40] {
        let s = series("self", w, "");
        if s > best.0 {
            best = (s, w)
        }
    }
    println!("Candidate weight {} (training set only)", best.1);
    if let Some(path) = std::env::args().nth(1) {
        assert!(series("previous", 12, &path) >= -2, "playing regression")
    }
}
