#![forbid(unsafe_code)]
use shf_core::*;
use std::{
    io::{self, BufRead},
    sync::{
        Arc,
        atomic::{AtomicBool, Ordering},
    },
    thread::{self, JoinHandle},
};
fn num<T: std::str::FromStr + PartialOrd>(s: &str, min: T, max: T) -> Result<T, String> {
    s.parse::<T>()
        .ok()
        .filter(|v| *v >= min && *v <= max)
        .ok_or_else(|| format!("invalid value {s}"))
}
fn rules(a: &[&str]) -> Result<Rules, String> {
    match a {
        [] => Rules::new(3, 3, 3),
        ["ultimate"] => Ok(Rules::ultimate()),
        ["gomoku"] => Rules::new(15, 15, 5),
        [w, h, k] => Rules::new(
            num(w, 1, MAX_SIDE)?,
            num(h, 1, MAX_SIDE)?,
            num(k, 2, MAX_SIDE)?,
        ),
        _ => Err("use W H K or ultimate".into()),
    }
}
fn configure(l: &mut Limits, k: &str, v: &str) -> Result<(), String> {
    match k.to_ascii_lowercase().as_str() {
        "depth" => l.depth = num(v, 1, 120)?,
        "nodes" => l.nodes = num(v, 1, u64::MAX)?,
        "movetime" => l.ms = num(v, 0, u64::MAX)?,
        "hash" => l.mb = num(v, 1, 512)?,
        "threads" => l.threads = num(v, 1, 16)?,
        "multipv" => l.pv = num(v, 1, 361)?,
        "weight" => l.weight = num(v, 1, 100)?,
        "exact" => l.exact = v.parse().map_err(|_| "expected true/false")?,
        _ => return Err("unknown option".into()),
    }
    Ok(())
}
fn report(r: &Report, rules: Rules) {
    println!(
        "info depth {} nodes {} nps {} time {} hashfull {} proof {}",
        r.depth,
        r.nodes,
        r.nps,
        r.ms,
        r.hashfull,
        match r.proof {
            Some(1) => "win",
            Some(-1) => "loss",
            Some(0) => "draw",
            _ => "unknown",
        }
    );
    for (j, v) in r.lines.iter().enumerate() {
        println!(
            "info multipv {} score value {} pv {}",
            j + 1,
            v.score,
            v.pv.iter()
                .map(|&i| rules.name(i))
                .collect::<Vec<_>>()
                .join(" ")
        )
    }
}
#[derive(Default)]
struct Job {
    stop: Arc<AtomicBool>,
    handle: Option<JoinHandle<()>>,
}
impl Job {
    fn finish(&mut self, cancel: bool) {
        if cancel {
            self.stop.store(true, Ordering::Relaxed)
        }
        if let Some(h) = self.handle.take() {
            h.join().unwrap()
        }
        *self = Self::default()
    }
}
fn main() {
    let mut b = Board::new(rules(&[]).unwrap());
    let mut options = Limits::default();
    let mut job = Job::default();
    println!("SecondHandFish 1.0.0");
    for line in io::stdin().lock().lines().map_while(Result::ok) {
        let a: Vec<_> = line.split_whitespace().collect();
        if a == ["quit"] {
            job.finish(true);
            break;
        }
        let result = (|| -> Result<(), String> {
            match a.as_slice() {
                [] => (),
                ["shf"] => {
                    println!("id name SecondHandFish\nid author SecondHandFish Contributors\nshfok")
                }
                ["isready"] => println!("readyok"),
                ["newgame", rest @ ..] => {
                    let r = rules(rest)?;
                    job.finish(true);
                    b = Board::new(r)
                }
                ["setoption", "name", k, "value", v] | ["setoption", k, v] => {
                    configure(&mut options, k, v)?
                }
                ["position", rest @ ..] => {
                    let rest = rest.strip_prefix(&["startpos"]).unwrap_or(rest);
                    let (config, moves) = rest.split_at(
                        rest.iter()
                            .position(|&s| s == "moves")
                            .unwrap_or(rest.len()),
                    );
                    let r = if config.is_empty() {
                        b.rules()
                    } else {
                        rules(config)?
                    };
                    let mut next = Board::new(r);
                    for m in moves.iter().skip(1) {
                        next.play(r.index(m).ok_or("bad coordinate")?)?
                    }
                    job.finish(true);
                    b = next;
                }
                ["go", rest @ ..] | ["bench", rest @ ..] => {
                    let mut l = options;
                    if a[0] == "bench" {
                        l.nodes = 100000;
                        l.ms = u64::MAX;
                        l.depth = 6
                    }
                    let mut it = rest.iter();
                    while let Some(k) = it.next() {
                        if *k == "infinite" {
                            l.ms = u64::MAX;
                            l.depth = 120;
                            l.nodes = u64::MAX
                        } else {
                            configure(&mut l, k, it.next().ok_or("missing value")?)?
                        }
                    }
                    job.finish(true);
                    let stop = job.stop.clone();
                    let pos = b.clone();
                    job.handle = Some(thread::spawn(move || {
                        let r = search(&pos, l, &stop, |v| report(v, pos.rules()));
                        report(&r, pos.rules());
                        println!(
                            "bestmove {}",
                            r.lines
                                .first()
                                .map_or("none".into(), |v| pos.rules().name(v.pv[0]))
                        )
                    }));
                    if a[0] == "bench" {
                        job.finish(false)
                    }
                }
                ["stop"] => job.finish(true),
                ["eval"] => println!(
                    "info score value {} tablebase {:?}",
                    b.eval(),
                    tablebase::probe(&b)
                ),
                ["perft", d] => {
                    let d = num(d, 0, 12)?;
                    let mut bound = 1u64;
                    let mut n = b.moves().count() as u64;
                    for _ in 0..d {
                        bound = bound.saturating_mul(n);
                        n = n.saturating_sub(1)
                    }
                    if bound > 500000000 {
                        return Err("perft too large".into());
                    }
                    println!("nodes {}", b.perft(d))
                }
                ["d"] => {
                    for i in 0..b.size() {
                        print!("{}", [".", "X", "O"][b.cell(i) as usize]);
                        if (i + 1) % b.rules().dimensions().0 == 0 {
                            println!()
                        }
                    }
                }
                ["help"] => println!(
                    "shf isready newgame [W H K|ultimate|gomoku] position [startpos] moves A1 ... setoption name Hash|Threads|MultiPV|Exact|Weight value V go [depth D nodes N movetime MS infinite] stop eval perft D bench d help quit"
                ),
                _ => return Err("unknown command, try help".into()),
            }
            Ok(())
        })();
        if let Err(e) = result {
            println!("info string error {e}")
        }
    }
    job.finish(false)
}
