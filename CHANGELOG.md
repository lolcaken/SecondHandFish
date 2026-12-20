# Change log

## Long targets and mobile board

- Cache long-line evaluations and detect draws when no winning line can remain.
- Probe opposing forcing replies, recognize immediate finishes even at zero thinking time and verify the two-in-a-row center strategy.
- Default to Unleashed and show exact reviews for the verified opening.
- Enlarge or fit large boards, keep coordinates visible, and reuse board and history buttons during analysis.
- Show move ranks and X/O variations together. Play engine moves immediately after each search. Keep pause and resume in Watch.
- Add a deterministic self-play example, independent move log checker and paired results against the previous release.

## Verified openings

- Added the first-player challenge for square boards with K=3 or K=4 and an independent strategy verifier.
- Added incremental directional patterns, counter-threat defenses and depth-first forcing search. Updated Ultimate sector evaluation.
- Added phone controls for the winning length and square presets through 32×32.
- Extended paired matches to custom targets and empty openings.

## 1.0.0

- Added classic Tic-Tac-Toe, rectangular connection games, freestyle Gomoku and Ultimate.
- Added verified classic play, a solved 4×4 opening book, selective tactical proofs, parallel root search and SHF.
- Added a touch-friendly WebAssembly demo with X and O, move reviews, optional sounds, multiple variations, replay and JSON import/export.
- Added property and exhaustive tests, Criterion benchmarks, paired matches, native build workflows and GitHub Pages support.
