# Engine design and boundaries

## State

A board shares immutable directional K-cell windows and cell-to-window indices via Arc. Two dynamically sized occupancy masks cover up to 65,536 cells. Each window and each directional list of windows through a square uses a start index, stride and length. A per-square reference count tracks the union of the 5×5 neighborhoods around played stones. Compact positions use the low u128 of each for verification. Ultimate uses u16 sector masks and eight winning triples. A move toggles one occupancy bit and one deterministic SplitMix64 key. Undo restores the previous sector metadata. Turn follows from stone count. The hash mixes the forced destination. A fresh cache belongs to one ruleset and one search.

The engine maintains per-window counts, a signed incremental sum, two-empty pressure and the number of active immediate threats. Overlapping windows represent open lines and broken sequences. Blocked windows score zero. Intersecting threats accumulate across directions. A high count alone does not establish a fork, because windows can share a defense. Tactical proof requires legal replies. Ultimate recomputes its local and macro evaluation using live sectors and ownership.

## Solvers

Classic minimax enumerates legal histories until the first terminal result. The dense i8 table uses X bits plus O bits shifted by nine. A value of 2 marks an unreachable index and 255 encodes -1 in the exported file. The separate shf-reference implementation uses literal triples and uncached array recursion. An exhaustive test also checks optimal move selection, perft and the exported image.

The independent 4×4 generator uses two u16 masks, literal win patterns and a base-three cache. It searches to terminal states, stopping at a winning child below the book horizon. Its records are little-endian u32 ternary index plus signed byte. Regenerate with `cargo run --release -p shf-reference --example four`. The book contains 12,857 positions, including ply four for child evaluation. Its lines show one move. The release test regenerates the book and verifies the root by separate full-depth PVS.

## Search

Iterative deepening ranks root moves by the previous result and widens aspiration windows on failure. Root symmetry uses only colour-preserving transforms, with no sector transforms in Ultimate. Native workers split roots round-robin and keep private bounded two-way tables and per-ply buffers. Nodes are divided among workers. A failed worker iteration discards that entire depth.

Negamax searches the principal child with a full window and scouts later moves with null windows. Cache entries store depth, move, score and bound. Ordering combines wins, forced blocks, overlapping line threats, hash move, killers, countermoves, history and central influence. When an opponent has an immediate win, only a counter-win or covering the winning cell can avoid defeat. This forced-reply rule is disabled in Ultimate. Selective search caps quiet candidates on larger boards, extends through urgent leaves by up to six plies and reduces late quiet moves by one ply. A reduced result raising alpha is verified at full depth. On positions above 1,024 cells, selective search also uses the neighborhood at the root after the first move. At a quiet horizon on K=4 and K=5 boards, an incremental combination mask identifies compound attacks to search through forcing replies. Symmetric alternatives and cache hits can yield shortened variations.

Exact search disables reductions, candidate caps, speculative extensions and selective threat search. Cache hits require both masks through 128 cells and are disabled on larger exact boards. Exact mode is automatic for at most 16 cells or nine remaining cells. Only complete outcomes and terminal bounds can generate exact-search proofs. Search caps are still respected. The selective cache on larger boards uses a 64-bit key plus a partial occupancy check and has a residual collision risk.

The tactical pass explores a bounded proof-number AND/OR tree. Its first pass focuses on consecutive immediate threats (VCF for K=5). Its second pass admits three-building attacks (VCT). Forced blocks collapse defender nodes, and otherwise all replies are required. Attackers can omit moves, so failure never proves a loss. Expansion descends by minimum proof number at attack nodes and minimum disproof number at defense nodes. The proof-number pass has a 13-ply horizon and shares a budget of up to 3,000 probes with continuous attacks and the depth-first threat search. A successful proof returns one representative line. A single center opening rule applies on empty odd K=5 boards with one PV.

## Runtime limits

No unsafe Rust in project crates. Stable scalar and integer operations are used without CPU-specific intrinsics. Cache size excludes the geometry, worker stacks, proof tree and reusable buffers. Time polling occurs every 64 nodes, so wall-clock limits are soft. If no iteration finishes, the engine returns the highest ordered legal fallback with a static score. Solved lookups bypass search budgets. Infinite analysis has finite depth and decisive-result stops. This is a CPU engine without learned weights, persistent cross-position TT or a comprehensive Gomoku book.

The CLI owns search threads and atomic cancellation. The web adapter validates replay and serializes states and reports. Each position starts an isolated worker, and termination plus an identity check rejects obsolete messages. Each worker loads the same Rust core and uses a single search thread. JavaScript controls the view, interaction, audio and communication. Analysis recomputes on position changes through the chosen budget. The browser has no separate playing algorithm.

## Search upgrade

On classic boards a small independent search ranks equivalent outcomes by distance to terminal play. Faster wins and longer resistance take precedence. The root outcome comes from the classic tablebase. For 4×4 after the opening, the same solver uses a ternary cache over at most twelve vacant cells (531,441 bytes). It runs for ordinary unbounded-node searches with at least 50 ms, polling for cancellation and falling back to iterative search on timeout. A completed solve provides all requested lines through the terminal position. Reported search costs exclude any abandoned small solver pass.

The incremental board now tracks distinct winning endpoints. A fork needs two separate defenses. An immediate win takes precedence over blocking. Ultimate treats drawn sectors as unavailable for both sides, weighs live macro lines and accounts for which sector the next player must enter.

Each root worker scouts later candidates against its current Kth score. A scout that can enter the top K is searched again. Symmetric positions map the whole variation back to the original coordinates. On unsolved non-Ultimate boards over 36 cells, the selective root normally keeps at least 12 representatives when available and expands the shortlist for forcing moves or a larger Multi-PV request. Depth comparisons must account for selectivity.

## Tactical search and cache

The search cache keeps two entries per bucket and uses depth, exact bounds, and the age of an entry to choose replacements. This follows the same general approach as Stockfish's [transposition table](https://github.com/official-stockfish/Stockfish/blob/84420a41c37c5a9581a3bdeea5165ba13c2135c0/src/tt.cpp).

Gomoku tracks candidate forks as moves are made and undone. At the search horizon it checks whether a candidate creates two distinct winning squares. A separate search follows consecutive fours. It checks for an immediate counter-win before considering the defender's block. On all standard connection boards, search can extend a leaf to defend against a threatened fork. Ultimate checks whether an immediate sector capture completes the macro line at the legal destination.


## Winning as X

The default search starts in the center of an empty square board when the target is two on sizes 2–32, three on sizes 4–32 or four on sizes 6–32. For a target of two, the opening cell has at least three neighbors and O can occupy only one. On even sizes it chooses the lower right of the central four squares. The independent release test verifies that move and the actual subsequent choices for every listed size. This is a strategy for the starting position. It does not solve every position on those boards.

The [verifier](../tests/exhaustive/openings.rs) builds straight lines directly from row and column coordinates and examines each cell. It enumerates every legal first O move. After each X response it rejects any open win for O. If X can finish next turn, only a block at that winning square needs further testing. Otherwise the verifier requires two different lines with a common empty square and distinct second gaps. O must occupy one of those three squares or make a threat to win next turn. The verifier tries every such defense, including attacks elsewhere on the board. A move outside this set allows X to take the common square, creating two wins that O cannot both cover. The engine takes direct wins and verified forks first.

The opening search in [forcing.rs](../crates/shf-core/src/threats/forcing.rs) uses a decreasing bound of at most three attacking moves before the final fork or direct win. Each new X turn verifies the continuation again. The first move and each subsequent choice have a separate limit of 512 probes, including when thinking time is zero. A smaller native node cap, an interrupted search, the SHF `exact true` override or changing X's moves can bypass the strategy. After the single starting center move, the engine knows O is lost and searches for resistance. An imported position with additional moves still requires a successful proof. The move reviewer checks a certified continuation before using a shallow score. The early return may supply only one line at depth zero. It reports the opening move alone on the empty board.

Run the complete check with `cargo test --release -p shf-core --test suite center_forces_win -- --nocapture`. Debug builds use the smaller sizes through 7×7. The release check covered 278,073 X decisions with a peak of 244 probes per decision. An empty four-in-a-row challenge finishes by X's sixth move. The same proof means O cannot force a draw against that play.

## Search on open boards

The Rust build generates two tables for targets four and five. Each direction around an empty point has eight neighbors with three possible states from a player's perspective. Friendly stones, empties and blockers (including board edges) give 6,561 combinations. Making a move updates only affected rays, and undo restores the previous sums. Scoring rewards open lines, broken lines and combinations across directions. The player to move gets extra weight for threats that can be played immediately. The scores guide search and never certify a win.

A stack of masks tracks cells within two steps of occupied squares. Selective move generation scans this region, while the root still scores the whole board. A fork defense intersects all sets of moves that could block each fork, then adds moves that make an immediate counter-threat. The solver checks distinct winning endpoints using actual windows. Continuous threat search may omit attacks, but a successful proof must cover every defense that can save the position. Quiet attacks in proof-number search still require every reply.

Ultimate evaluates control of each local board from unblocked triples. Products across the eight macro lines give more value to linked sectors. The score includes the effect of a legal capture at the next destination and the freedom to play anywhere after being sent to a closed sector.

## Long targets and defensive checks

For K≥6, every cell caches two sums of the potential of its unblocked windows. The first stone gives a line to one player. A second color permanently blocks that line until undo. Updates apply the difference to the K cells of each affected window and maintain a blocked-window counter. When every window is mixed, all remaining legal continuations draw. The protocol still allows legal moves until the board is filled. Browser matches stop on the certificate. The separate self-play runner fills every drawn board for independent replay.

On long targets, threat search can try a move in a window with three gaps, as well as direct forcing moves. A speculative setup only proves a win if the defender search succeeds. The selective root for targets four and five on boards over 36 cells also checks the opponent's forcing replies when they have an active threat-building move. A probe gets up to 48 visits per candidate, with a shared ceiling of 1,200 visits and one eighth of the first worker's node allowance. An inconclusive probe retains the move. The search retains the original candidate set if all probes find losses. Exact mode skips this filter.
