# Measured checks

Run on an x86-64 Linux cloud machine reporting AMD EPYC 9V74, stable Rust 1.90.0. These timings depend on the VM, cache and concurrent load. No GPU or hardware-specific compiler flags.

## Criterion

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
