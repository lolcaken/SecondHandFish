mod order;
mod root;
use crate::{transposition::Cache, *};
use serde::Serialize;
use std::sync::atomic::{AtomicBool, Ordering};
use web_time::Instant;
const INF: i32 = 1100000;
pub const WIN: i32 = 1000000;
#[derive(Clone, Copy)]
pub struct Limits {
    pub depth: u8,
    pub nodes: u64,
    pub ms: u64,
    pub mb: usize,
    pub threads: usize,
    pub pv: usize,
    pub exact: bool,
    pub weight: i32,
}
impl Default for Limits {
    fn default() -> Self {
        Self {
            depth: 10,
            nodes: u64::MAX,
            ms: 1000,
            mb: 8,
            threads: 1,
            pv: 3,
            exact: false,
            weight: 12,
        }
    }
}
#[derive(Serialize, Clone, Debug)]
pub struct Line {
    pub score: i32,
    pub pv: Vec<usize>,
}
#[derive(Serialize, Clone, Default, Debug)]
pub struct Report {
    pub depth: u8,
    pub nodes: u64,
    pub ms: u64,
    pub nps: u64,
    pub hashfull: usize,
    pub lines: Vec<Line>,
    pub proof: Option<i8>,
}
struct Engine<'a> {
    start: Instant,
    stop: &'a AtomicBool,
    l: Limits,
    nodes: u64,
    table: Cache,
    order: order::Order,
    buffers: Vec<Vec<(i32, usize)>>,
    paths: Vec<Vec<usize>>,
}
impl Engine<'_> {
    fn tick(&mut self) -> Option<()> {
        if self.nodes >= self.l.nodes
            || self.stop.load(Ordering::Relaxed)
            || self.nodes & 63 == 0 && self.start.elapsed().as_millis() >= self.l.ms as u128
        {
            return None;
        }
        self.nodes += 1;
        Some(())
    }
    fn visit(&mut self, b: &mut Board, d: u8, mut alpha: i32, beta: i32, ext: u8) -> Option<i32> {
        self.tick()?;
        let p = b.ply();
        self.paths[p].clear();
        if b.result() != 0 {
            return Some(if b.result() == 3 { 0 } else { p as i32 - WIN });
        }
        if b.dead_draw() {
            return Some(0);
        }
        // A winning square is a fact even on the horizon. Two distinct
        // unanswered wins also settle this branch without searching siblings.
        let mut block = None;
        if !b.r.ultimate && b.urgent > 0 {
            if let Some(i) = b.winning_moves(b.turn()).next() {
                self.paths[p].push(i);
                return Some(WIN - p as i32 - 1);
            }
            let mut losses = b.winning_moves(1 - b.turn());
            block = losses.next();
            if let (Some(i), Some(j)) = (block, losses.next()) {
                self.paths[p].extend([i, j]);
                return Some(p as i32 + 2 - WIN);
            }
        }
        if b.r.ultimate
            && let Some(i) = b.ultimate_win_now()
        {
            self.paths[p].push(i);
            return Some(WIN - p as i32 - 1);
        }
        // A fork is a forced win when two different squares complete the
        // line and the opponent has no immediate win of their own.
        let fork = if !b.r.ultimate && block.is_none() {
            b.fork_moves(b.turn()).next()
        } else {
            None
        };
        if let Some(fork) = fork {
            b.play(fork).unwrap();
            let endpoints = {
                let attacker = 1 - b.turn();
                let mut wins = b.winning_moves(attacker);
                wins.next().zip(wins.next())
            };
            b.undo();
            if let Some((first, second)) = endpoints {
                self.paths[p].extend([fork, first, second]);
                return Some(WIN - p as i32 - 3);
            }
        }
        let defenses = if !self.l.exact && !b.r.ultimate && block.is_none() && (d > 0 || ext >= 5) {
            b.fork_defenses()
        } else {
            None
        };
        if d == 0 && defenses.is_none() && (self.l.exact || ext == 0 || block.is_none()) {
            let mut best = b.weighted(self.l.weight).clamp(-450000, 450000);
            // At a quiet frontier, verify compound attacks before settling
            // for the static score. Only one such extension per path.
            if !self.l.exact && ext == 6 && best < beta && matches!(b.r.k, 4 | 5) {
                for m in b.combinations().cells(b.size()).collect::<Vec<_>>() {
                    b.play(m).unwrap();
                    let reply = self.visit(b, 0, -beta, -alpha.max(best), ext - 1);
                    b.undo();
                    let score = -reply?;
                    if score > best {
                        best = score;
                        let (here, next) = self.paths.split_at_mut(p + 1);
                        here[p].clear();
                        here[p].push(m);
                        here[p].extend_from_slice(&next[0]);
                        if best >= beta {
                            break;
                        }
                    }
                }
            }
            return Some(best);
        }
        let cached = if self.l.exact && b.size() > 128 {
            None
        } else {
            self.table.get(b)
        };
        if let Some(e) = cached.filter(|e| {
            d > 0
                && e.depth >= d
                && (e.bound == 0
                    || e.bound > 0 && e.score >= beta
                    || e.bound < 0 && e.score <= alpha)
        }) {
            self.paths[p].push(e.best as usize);
            return Some(e.score);
        }
        let buf = &mut self.buffers[p];
        if let Some(i) = block {
            buf.clear();
            buf.push((8000000, i));
        } else if let Some(ref defenses) = defenses {
            buf.clear();
            for i in defenses.cells(b.size()) {
                let [_, _, a, z, c] = b.patterns(i);
                buf.push((a * 400000 + z * 20000 + c * self.l.weight, i));
            }
            if buf.is_empty() {
                // Any move allows a fork next turn. Show one complete refutation.
                let m = b.fork_moves(1 - b.turn()).next().unwrap();
                b.play(m).unwrap();
                let fork = b.fork_moves(b.turn()).next().unwrap();
                b.play(fork).unwrap();
                self.paths[p].extend([m, fork]);
                self.paths[p].extend(b.winning_moves(1 - b.turn()).take(2));
                b.undo();
                b.undo();
                return Some(p as i32 + 4 - WIN);
            }
            buf.sort_unstable_by(|a, b| b.cmp(a));
        } else {
            self.order.generate(
                b,
                d,
                cached.map(|e| e.best as usize),
                buf,
                self.l.weight,
                !self.l.exact,
            )
        }
        let count = buf.len();
        let old = alpha;
        let mut best = -INF;
        let mut mv = 0;
        let extend = (defenses.is_some() && d == 0 || block.is_some()) && ext > 0 && !self.l.exact;
        let next = if extend { d } else { d.saturating_sub(1) };
        let remain = ext - u8::from(extend);
        for j in 0..count {
            let (priority, i) = self.buffers[p][j];
            b.play(i).unwrap();
            let result = (|| {
                if j == 0 {
                    return self.visit(b, next, -beta, -alpha, remain).map(|s| -s);
                }
                let reduce =
                    !self.l.exact && j >= 5 && d >= 3 && priority < 200000 && !b.r.ultimate;
                let mut s = -self.visit(b, next - u8::from(reduce), -alpha - 1, -alpha, remain)?;
                if reduce && s > alpha {
                    s = -self.visit(b, next, -alpha - 1, -alpha, remain)?
                }
                if s > alpha && s < beta {
                    s = -self.visit(b, next, -beta, -alpha, remain)?
                }
                Some(s)
            })();
            b.undo();
            let s = result?;
            if s > best {
                mv = i;
                best = s;
                let (left, right) = self.paths.split_at_mut(p + 1);
                let path = &mut left[p];
                path.clear();
                path.push(i);
                path.extend_from_slice(&right[0]);
            }
            alpha = alpha.max(s);
            if alpha >= beta {
                self.order.record(b, i, d);
                break;
            }
        }
        if d > 0 {
            self.table.put(
                b,
                d,
                best,
                mv,
                if best <= old {
                    -1
                } else if best >= beta {
                    1
                } else {
                    0
                },
            )
        }
        Some(best)
    }
    fn root(&mut self, b: &mut Board, i: usize, d: u8, guess: i32) -> Option<Line> {
        b.play(i).unwrap();
        let mut window = if d > 2 { 250 } else { INF * 2 };
        let result = loop {
            let Some(v) = self.visit(b, d - 1, -guess - window, -guess + window, 6) else {
                break None;
            };
            if (-v - guess).abs() < window {
                let mut pv = vec![i];
                pv.extend_from_slice(&self.paths[b.ply()]);
                break Some(Line { score: -v, pv });
            }
            window = if v.abs() > 500000 {
                INF * 2
            } else {
                window * 4
            };
        };
        b.undo();
        result
    }
}
fn timed(mut r: Report, start: Instant) -> Report {
    let elapsed = start.elapsed();
    r.ms = elapsed.as_millis() as u64;
    r.nps = (r.nodes as f64 / elapsed.as_secs_f64().max(1e-9)) as u64;
    r
}
pub fn search(
    board: &Board,
    mut l: Limits,
    stop: &AtomicBool,
    mut info: impl FnMut(&Report),
) -> Report {
    let start = Instant::now();
    let mut b = board.clone();
    let mut r = Report::default();
    if b.result() != 0 {
        r.proof = Some(if b.result() == 3 { 0 } else { -1 });
        return timed(r, start);
    }
    l.pv = l.pv.clamp(1, b.size());
    l.weight = l.weight.clamp(1, 100);
    if b.dead_draw() {
        r.proof = Some(0);
        r.nodes = 1;
        r.lines = b
            .moves()
            .take(l.pv)
            .map(|m| Line {
                score: 0,
                pv: vec![m],
            })
            .collect();
        return timed(r, start);
    }
    if b.r.classic() {
        r.proof = tablebase::probe(&b);
        r.nodes = 1;
        r.depth = (9 - b.ply()) as u8;
        for i in [4, 0, 2, 6, 8, 1, 3, 5, 7] {
            if b.legal(i) {
                b.play(i).unwrap();
                let mut pv = vec![i];
                pv.extend(tablebase::line(&mut b, &mut r.nodes));
                r.nodes += 1;
                r.lines.push(Line {
                    score: -i32::from(tablebase::probe(&b).unwrap()) * WIN,
                    pv,
                });
                b.undo()
            }
        }
        r.lines.sort_by_key(|v| -v.score);
        r.lines.truncate(l.pv);
        return timed(r, start);
    }
    if !l.exact
        && b.ply() < 4
        && let Some(v) = tablebase::four(&b)
    {
        r.proof = Some(v);
        r.nodes = 1;
        r.depth = (16 - b.ply()) as u8;
        for i in [5, 6, 9, 10, 0, 3, 12, 15, 1, 2, 4, 7, 8, 11, 13, 14] {
            if b.legal(i) {
                b.play(i).unwrap();
                let score = -i32::from(tablebase::four(&b).unwrap()) * WIN;
                r.nodes += 1;
                r.lines.push(Line { score, pv: vec![i] });
                b.undo()
            }
        }
        r.lines.sort_by_key(|v| -v.score);
        r.lines.truncate(l.pv);
        return timed(r, start);
    }
    // Reserve only a small, deterministic number of probes for the
    // certified opening. As with the solved tables, skip the wall clock.
    if !l.exact {
        let mut probes = 0;
        let solution = crate::threats::opening(&mut b, || {
            if probes >= l.nodes.min(512) || stop.load(Ordering::Relaxed) {
                return false;
            }
            probes += 1;
            true
        });
        if let Some(pv) = solution {
            r.proof = Some(1);
            r.nodes = probes;
            r.lines.push(Line {
                score: WIN - pv.len() as i32,
                pv,
            });
            return timed(r, start);
        }
        r.nodes = probes;
        l.nodes -= probes;
    }
    let initial = r.nodes;
    // Immediate finishes and two independent opposing wins are decisive
    // even before the first timed iteration. Keep full rankings for reviews.
    if !l.exact && !b.r.ultimate && b.urgent > 0 && l.nodes > 0 && !stop.load(Ordering::Relaxed) {
        let mut wins = b.winning_moves(b.turn());
        let mut threats = b.winning_moves(1 - b.turn());
        if let Some(m) = wins.next() {
            r.proof = Some(1);
            r.lines = std::iter::once(m)
                .chain(wins)
                .take(l.pv)
                .map(|i| Line {
                    score: WIN - 1,
                    pv: vec![i],
                })
                .collect();
        } else if let (Some(a), Some(z)) = (threats.next(), threats.next()) {
            r.proof = Some(-1);
            r.lines = [a, z]
                .into_iter()
                .take(l.pv)
                .map(|i| Line {
                    score: 2 - WIN,
                    pv: vec![i, if i == a { z } else { a }],
                })
                .collect();
        }
        if r.proof.is_some() {
            r.nodes += 1;
            return timed(r, start);
        }
    }
    // All possible O responses to this particular opening were verified.
    // Continue searching for the most resilient defense.
    let known_loss =
        b.ply() == 1 && b.r.winning_opening() && b.last() == Some(b.r.w / 2 * (b.r.w + 1));
    let n = b.size();
    let left = n - b.ply();
    l.exact |= left <= 9 || n <= 16;
    let mut threads = l.threads.clamp(1, 16);
    if cfg!(target_arch = "wasm32") {
        threads = 1
    }
    let (reps, transforms) = order::orbits(&b);
    let mut engines: Vec<_> = (0..threads)
        .map(|j| Engine {
            start,
            stop,
            l: Limits {
                nodes: l.nodes / threads as u64 + u64::from((j as u64) < l.nodes % threads as u64),
                ..l
            },
            nodes: 0,
            table: Cache::new(l.mb.clamp(1, 512) * 1048576 / threads),
            order: order::Order {
                history: vec![0; n * 2],
                counter: vec![u32::MAX; n],
                killers: [[u32::MAX; 2]; 32],
            },
            buffers: vec![vec![]; n + 1],
            paths: vec![vec![]; n + 1],
        })
        .collect();
    let mut moves = vec![];
    engines[0].order.generate(
        &b,
        0,
        None,
        &mut moves,
        l.weight,
        n > 1024 && !l.exact && b.ply() > 0,
    );
    if !l.exact
        && !b.r.ultimate
        && b.urgent == 0
        && b.fork_moves(b.turn()).next().is_none()
        && let Some(defenses) = b.fork_defenses()
        && defenses.cells(n).next().is_some()
    {
        moves.sort_by_key(|&(_, i)| !defenses.has(i));
        if l.pv == 1 {
            moves.retain(|&(_, i)| defenses.has(i));
        }
    }
    let first = moves[0].1;
    r.lines.push(Line {
        score: b.eval(),
        pv: vec![first],
    });
    // Opening book for odd freestyle boards.
    if !l.exact && b.ply() == 0 && b.r.k == 5 && b.r.w % 2 == 1 && b.r.h % 2 == 1 && l.pv == 1 {
        r.lines[0].pv[0] = n / 2;
        return timed(r, start);
    }
    if !l.exact && !b.r.ultimate && b.ply() >= (2 * b.r.k).saturating_sub(5) && moves[0].0 >= 350000
    {
        let e = &mut engines[0];
        let cap = (l.nodes / threads as u64 / 10).min(3000);
        if let Some(pv) = crate::threats::prove(&mut b, cap, || e.tick().is_some()) {
            r.lines = vec![Line {
                score: WIN - pv.len() as i32,
                pv,
            }];
            r.proof = Some(1);
            r.nodes = initial + e.nodes;
            return timed(r, start);
        }
    }
    let mut roots: Vec<_> = moves
        .iter()
        .filter(|(_, i)| reps[*i] == *i)
        .map(|&(_, i)| (i, 0))
        .collect();
    if !l.exact && !b.r.ultimate && n > 36 {
        // Retain forcing candidates before limiting quiet alternatives.
        let tactical = moves.iter().take_while(|m| m.0 >= 200000).count();
        roots.truncate(12.max(l.pv).max(tactical));
        // Test the opponent's forcing replies before spending the main
        // budget on quiet moves. Only discard proven losses, and retain
        // the original list if no alternative survived the probe.
        if matches!(b.r.k, 4 | 5) && b.urgent == 0 && b.forcing_moves(1 - b.turn()).next().is_some()
        {
            let e = &mut engines[0];
            let budget = (e.l.nodes / 8).min(1200);
            let mut safe = Vec::with_capacity(roots.len());
            for &(m, g) in &roots {
                let mut remaining = 48;
                if !crate::threats::refuted(&mut b, m, || {
                    remaining -= 1;
                    remaining >= 0 && e.nodes < budget && e.tick().is_some()
                }) {
                    safe.push((m, g));
                }
            }
            if !safe.is_empty() {
                roots = safe;
                r.lines[0].pv[0] = roots[0].0;
            }
        }
    }
    let mut by_move = vec![usize::MAX; n];
    for d in 1..=l.depth.min(left.min(120) as u8) {
        for engine in &mut engines {
            engine.table.next_generation();
        }
        let run = |j: usize, e: &mut Engine| {
            e.stripe(board, d, roots.iter().skip(j).step_by(threads).copied())
        };
        let results = if threads == 1 {
            run(0, &mut engines[0])
        } else {
            std::thread::scope(|s| {
                let jobs: Vec<_> = engines
                    .iter_mut()
                    .enumerate()
                    .map(|(j, e)| s.spawn(move || run(j, e)))
                    .collect();
                jobs.into_iter()
                    .map(|h| h.join().unwrap())
                    .collect::<Option<Vec<_>>>()
                    .map(|v| v.into_iter().flatten().collect())
            })
        };
        let Some(mut lines) = results else { break };
        // Index completed roots once, including when Multi-PV requests every move.
        for (index, line) in lines.iter().enumerate() {
            by_move[line.pv[0]] = index;
        }
        for (i, g) in &mut roots {
            *g = lines[by_move[*i]].score
        }
        roots.sort_by_key(|x| -x.1);
        for &(_, i) in &moves {
            if reps[i] != i {
                let Some(line) = lines.get(by_move[reps[i]]) else {
                    continue;
                };
                let pv = line
                    .pv
                    .iter()
                    .map(|&m| order::transform(&b, m, transforms[i]))
                    .collect();
                lines.push(Line {
                    score: line.score,
                    pv,
                })
            }
        }
        lines.sort_by_key(|v| -v.score);
        lines.truncate(l.pv);
        r.lines = lines;
        r.depth = d;
        r.nodes = initial + engines.iter().map(|e| e.nodes).sum::<u64>();
        r.hashfull = engines.iter().map(|e| e.table.used).sum::<usize>() * 1000
            / engines.iter().map(|e| e.table.len()).sum::<usize>();
        if l.exact && (d as usize == left || r.lines[0].score.abs() > 500000) {
            r.proof = Some(r.lines[0].score.signum() as i8)
        }
        r = timed(r, start);
        info(&r);
        if r.proof.is_some() || r.lines[0].score > 500000 {
            break;
        }
    }
    r.nodes = initial + engines.iter().map(|e| e.nodes).sum::<u64>();
    if known_loss {
        r.proof = Some(-1);
        for line in &mut r.lines {
            if line.score > -500000 {
                line.score = -WIN;
            }
        }
    }
    timed(r, start)
}
