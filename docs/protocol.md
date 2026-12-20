# SHF 1.0

Use one whitespace-delimited command per line. The banner is SecondHandFish 1.0.0. Commands are lowercase. Files A–IV run left to right on boards up to 256 columns and ranks run down from 1. X plays first. Errors begin with `info string error`.

| Command | Meaning |
|---|---|
| shf | Identity and shfok |
| isready | Immediate readyok, including during search |
| newgame [W H K or ultimate or gomoku] | Clear board. Bare command restores classic. Gomoku selects 15×15 K=5 |
| position [startpos] [W H K or ultimate or gomoku] [moves A1 B2 …] | Replay from an empty board, using current rules if omitted. Invalid histories leave the position intact |
| setoption name KEY value VALUE | Persist an engine setting for future searches. Short form setoption KEY VALUE |
| go [KEY VALUE …] | Search asynchronously with per-call overrides |
| go infinite | Clear time and node limits, deepen until stop, a decisive result or depth 120 |
| stop | Signal cancellation and join the native search |
| eval | Static evaluation from side to move and optional 3×3 outcome |
| perft D | Count paths of exactly D plies, ending early games contribute zero. Maximum D is 12, with a size guard |
| bench | Synchronous depth 6, 100000-node search on current position. Accepts go overrides |
| d | Print X, O and empty cells |
| help | Command summary |
| quit | Cancel, join and exit |

Options are case-insensitive. Depth 1–120 defaults to 10. Nodes accepts positive u64 values and defaults to unlimited. Movetime accepts zero or more milliseconds and defaults to 1000. Hash 1–512 sets the combined TT budget in MiB, default 8. Threads 1–16 defaults to 1. MultiPV 1–361 defaults to 3. Weight 1–100 defaults to 12 and adjusts two-empty-line pressure and ordering. Exact true or false disables selective pruning and bypasses the 4×4 book and the verified center strategy when true. A time-limited exact search can return unknown.

The engine emits completed iterations and a final summary. Final counters include interrupted work. Depth and lines refer to the last completed iteration. For table lookups depth gives the remaining game horizon, and nodes counts probes including variation construction. Book moves and short threat proofs can finish at depth zero. NPS uses elapsed wall time. Hashfull is occupied slots per thousand. Proof is win, loss, draw or unknown from the side to move. Scores near ±1000000 indicate decisive lines, which can be speculative unless proof is set. The final line is bestmove followed by a coordinate or none. The board is unchanged. New searches and position changes stop prior jobs. End of input waits for the current job.

Use `position 19 19 4` followed by `go` for the four-in-a-row challenge. The default center strategy applies to square boards with K=4 and sides 6–32, K=3 and sides 4–32, and K=2 and sides 2–32. Keep at least 512 nodes per decision and leave Exact off to use it. The strategy can finish at depth zero even with zero thinking time.
