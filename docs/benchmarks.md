# Measured checks

Run on an x86-64 Linux cloud machine reporting AMD EPYC 9V74, stable Rust 1.90.0. These timings depend on the VM, cache and concurrent load. No GPU or hardware-specific compiler flags.

## Long targets and defensive search

A paired match against the [previous published version](https://github.com/lolcaken/SecondHandFish/commit/d565f24091ad5b3402a0b115b541f7acf9897064) used one engine thread, 1 MiB hash, a depth limit of 120 and one variation. Each pair reuses the same two-stone opening with sides reversed. The counts are from the new engine's perspective. A separate Python replay checked every move, stop point and result.

| Target | Board sides | Nodes per move | Wins | Draws | Losses |
| --- | --- | ---: | ---: | ---: | ---: |
| [Five](fives.txt) | 7, 10, 15, 19, 25, 32 | 2,500 | 50 | 21 | 49 |
| [Six to ten](long-targets.txt) | 10, 15, 19 | 512 | 0 | 64 | 0 |

The five-in-a-row score of 50.4% is close to even. These matches do not establish a strength advantage. On the long-target set, the new engine visited 1,758,388 nodes against 3,345,232 for the previous version, about 47% fewer. The dead-draw shortcut skips further search in fully blocked positions. The timing fields include concurrent load and should not be used for speed comparisons.

Reproduce with the archived executable at `./published`.

```sh
python3 scripts/match.py ./published target/release/secondhandfish --seed 1741 --nodes 2500 --boards 7 10 15 19 25 32 --pairs 10 --log fives.jsonl
python3 scripts/match.py ./published target/release/secondhandfish --seed 482 --nodes 512 --boards 10k6 15k6 19k6 10k7 15k7 15k8 15k9 15k10 --pairs 4 --log long.jsonl
python3 scripts/verify_rows.py fives.jsonl long.jsonl
```

### Self-play through ten in a row

The [Rust runner](../crates/shf-tools/examples/selfplay.rs) plays two games concurrently. Each engine uses a single search thread, 1 MiB hash and the Unleashed depth ceiling of 120. The arguments specify node limit, variation count, first opening, exclusive end and square sizes. Opening 0 is empty. Openings 1–9 fix X at the center and vary O's reply. The large matrix has 450 games per node budget, 50 for each target from two through ten. Small boards add 35 empty starts through the longest legal target. Game order and elapsed time may vary.

```sh
cargo build --locked --release -p shf-tools --example selfplay
target/release/examples/selfplay 2500 3 0 10 10 15 19 25 32 > main.csv
target/release/examples/selfplay 512 3 0 10 10 15 19 25 32 > quick.csv
target/release/examples/selfplay 2500 3 0 1 3 4 5 6 7 8 9 > small.csv
python3 scripts/verify_rows.py main.csv quick.csv small.csv
```

The checker scans outward from each move in four directions using a plain Python grid. It rejects duplicates, off-board coordinates, mismatched prescribed openings, moves after victory, incomplete draws and mismatched results. Wins by one mark in a self-play sample do not prove a winning strategy.

## Verified opening upgrade vs 0a9855d

The published build at `0a9855d` was archived before development. All games used one worker, 1 MiB of hash per engine, MultiPV 1 and a depth ceiling of 120. Each pair uses the same opening and swaps sides. No position was adjudicated. Reports give the new version's wins, draws and losses. The deterministic node run and clock run use different seeds from development.

| Run | Wins | Draws | Losses | Score |
| --- | ---: | ---: | ---: | ---: |
| [Empty K=4 boards](center.txt), 6×6 through 32×32, X only | 27 | 0 | 0 | 100% |
| Same openings, O only | 4 | 0 | 23 | 14.8% |
| [Paired openings](equal-nodes.txt), 2,500 nodes each, all 13 settings | 158 | 54 | 100 | 59.3% |
| Subset of the previous row, K=5 on 19×19, 25×25 and 32×32 | 42 | 0 | 30 | 58.3% |
| [Clock match](equal-time.txt), 12 ms each, K=5 on the same large boards | 57 | 0 | 15 | 79.2% |

The 19×19 K=5 result was 10 wins and 14 losses at equal nodes and 21 wins and 3 losses on the clock. Opening selection and resource limits matter. The paired openings start with two legal moves, so they can fall outside the verified center strategy. Large K=4 games favor the first player. The clock is a soft target, and process overhead and VM load affect wall times. These samples do not establish human Elo or guarantee a result in other games.

Reproduce from the repository root with the archived build at `./published` and the new release binary at `target/release/secondhandfish`.

```sh
python3 scripts/match.py ./published target/release/secondhandfish --empty --nodes 2500 --boards 6k4 7k4 8k4 9k4 10k4 11k4 12k4 13k4 14k4 15k4 16k4 17k4 18k4 19k4 20k4 21k4 22k4 23k4 24k4 25k4 26k4 27k4 28k4 29k4 30k4 31k4 32k4 --seed 7331
python3 scripts/match.py ./published target/release/secondhandfish --pairs 12 --nodes 2500 --boards 5 6 7 8 10 15 19 25 32 19k4 25k4 32k4 ultimate --seed 7331
python3 scripts/match.py ./published target/release/secondhandfish --pairs 12 --ms 12 --boards 19 25 32 --seed 9917
```

### Current Criterion run

The same benchmark harness measured a 3.40 ns warm lookup, 11.50 ms for classic perft 6, 17.82 ms for the exact depth-eight 4×4 search and 86.32 µs for 15×15 depth two. The perft measurement is slower than the older figure below. The 15×15 search uses different candidate selection, so these timings alone cannot establish a change in playing strength.

## Criterion (earlier version)

The final `cargo bench` sample used ten measurements, one second of warm-up and a two-second target sampling period. Times include setup performed inside each iteration. Positions in the search cases start with A1 B2, 1 MiB hash, a single worker and no time limit.

| Case | Estimate | Criterion interval |
|---|---:|---:|
| Warm classic lookup | 2.756 ns | 2.667–2.837 ns |
| Empty classic perft 6 | 6.668 ms | 6.186–7.038 ms |
| 4×4 K=4 exact search depth 8, book bypassed | 31.197 ms | 29.461–33.818 ms |
| 15×15 K=5 search depth 2 | 2.434 ms | 2.329–2.635 ms |

On the earlier build the last case took 20.426 ms. Tracking urgent windows incrementally skips full candidate sorting at quiet leaves. The first rerun measured 2.392 ms. The 4×4 benchmark showed no clear improvement. A full empty 4×4 search with 8 MiB hash in an earlier run visited 2,387,103 nodes in 1,023 ms. The release test checks the result, never a machine-specific time threshold.

## Matches

[Raw results](tournament.txt) show W/D/L from the candidate's perspective. Each series uses ten deterministic two-stone openings with seed 2026 and swaps sides. The candidate receives 2,500 nodes, 1 MiB of cache and a depth ceiling of five. The 60-second guard was nonbinding. The reference comparison is 3×3. The others use 5×5 K=4. Opponents use random legal moves, one-ply evaluation, two-ply minimax and three-ply alpha-beta. The previous binary corresponds to the search in local development commit cc66902, before quiet-leaf optimization. Depth averages include zero-depth tactical proofs. Tablebase nodes count probes. Times in the text file round to milliseconds.

| Opponent | Wins | Draws | Losses |
|---|---:|---:|---:|
| Random | 20 | 0 | 0 |
| Greedy | 13 | 4 | 3 |
| Minimax | 4 | 12 | 4 |
| Alpha-beta | 8 | 4 | 8 |
| Classic reference | 5 | 10 | 5 |
| Previous build | 9 | 2 | 9 |

The reference games start **after** the seeded opening. Some openings already lose against perfect replies. Side swaps expose both players to that disadvantage. These losses do not occur from an empty board with optimal play. The full state verification is the stronger test.

Relative Elo uses 400 log10(p/(1−p)), counting draws as half points. Intervals transform approximate 95% Wilson score bounds. Endpoints of 0 or 1 produce unbounded estimates. Paired openings are correlated, so these small-sample ranges are descriptive, unsuitable for ranking claims. Training weights 4, 20 and 40 against default 12 yielded a best margin of one game. The default remains unchanged pending independent validation.

The tactical check passed six of six cases, consisting of a broken-line win, a mandatory defense and an open-four combination plus their rotations. This is a smoke test with three distinct patterns. Peak RSS was 2,936 KiB in the tournament run measured using GNU time, with a 1 MiB cache for candidate searches. The 4×4 generator, web browser, and larger TT settings have different memory requirements. There is no established large-board Elo or measured record against expert human players.

## Head-to-head upgrade check

Compared with main at bc4d74a, using 16 seeded openings per board with both colors, one thread, one variation, 1 MiB hash and 2,500 nodes per move. Reproduce with `python3 scripts/match.py /path/to/old target/release/secondhandfish --nodes 2500 --pairs 16`. See [the final run](upgrade.txt) for binary hashes, depths and wall times.

| Board | Wins | Draws | Losses |
| --- | ---: | ---: | ---: |
| 5×5 | 9 | 18 | 5 |
| 7×7 | 0 | 31 | 1 |
| 10×10 | 16 | 3 | 13 |
| 15×15 | 31 | 0 | 1 |
| Ultimate | 24 | 6 | 2 |
| Total | 80 | 58 | 22 |

The candidate scored 109 of 160 points (68.1%). The strongest gains in this sample were on 15×15 and Ultimate. The 7×7 sample favored the older build by one game. These are small, paired samples using fixed node limits. They do not measure human play or imply the same gain at every time limit.
