# SecondHandFish

**Three squares ahead.** A Rust Tic-Tac-Toe and Gomoku engine with exact solving, tactical search, WebAssembly and interactive position analysis. GPL-3.0-only.

![SecondHandFish reviewing an X and O position](docs/demo.png)

## Play

**[Play in your browser](https://lolcaken.github.io/SecondHandFish/)** · [Mobile screenshot](docs/mobile.png) · [Benchmark report](docs/benchmarks.md)

**[Challenge the engine on 19×19](https://lolcaken.github.io/SecondHandFish/?challenge=19)** · [25×25](https://lolcaken.github.io/SecondHandFish/?challenge=25) · [32×32](https://lolcaken.github.io/SecondHandFish/?challenge=32)

You play O against SecondHandFish Unleashed. X starts in the center. With four in a row to win, it can force a victory in at most six X moves from the empty board. Try to make it use all six. Open **New game → Play as O** to try the 19×19 challenge again. Change the number in the challenge link to choose any square size from 6 through 32.

On your phone, tap **Vs engine** for an empty board or **New game** to play as O. Tap a square to move. Scroll down for the evaluation, engine lines and move review. Tap the left and right arrows to replay the game. The sound button is beside the theme and settings buttons. Use the corner icon to expand the board. On grids of 10 or more, tap the magnifier to switch between the entire board and larger touch targets. Swipe to pan. Coordinates stay visible and the view follows moves outside the viewport.

Open the packaged **SecondHandFish.html** in a modern browser. If local module workers are restricted, serve its folder with `python3 -m http.server 8100` and visit the file through localhost. No external services, fonts or audio files are needed.

The demo opens on a 3×3 tactic. Press **Vs engine** to face the engine from an empty board. **New game** lets you choose X or O, local two-player, engine matches or analysis. The sliders icon opens the same settings without resetting the position. Click a variation to play it, choose a past move to review it or start a new branch, and use the sound icon to mute cues. The arrow option connects successive moves in a variation. Hover over a line to trace it.

The size menu offers 3×3 with K=3, sizes 4–6 with K=4 and sizes 7, 8, 10, 15, 19, 21, 25, 30, 32, 48, 64, 96, 128, 192 and 256 with K=5. Tap **5 in a row** above the board to change the target for both X and O and start a new game. Custom sides range from 1 to 256 and K from 2 through the longer side. Freestyle wins include overlines. Ultimate uses a 9×9 grid. Your cell within a sector selects the next sector. Closed destinations allow free choice. Win three sectors in a line.

**Position** copies or imports JSON. For example, `{"w":3,"h":3,"k":3,"u":false,"moves":[0,4,8,6]}` uses zero-based row-major cells. Ultimate requires 9, 9, 3 and true. Rust replays every move before accepting an import.

### Choose a mode

| Mode | Who plays | When to use it |
| --- | --- | --- |
| Analysis | You place both X and O | Study a position. The numbers rank candidate moves, and tapping a line plays its first move. |
| Vs engine | You choose X or O in New game | Practice against Rust. X starts. Undo takes you back to your turn. |
| Watch | Two engines | Follow a match. Pause to inspect the lines, then resume. |
| Two players | Two people sharing a device | Pass the phone after each turn. No automatic reply or suggested line. |

Switch to Analysis to study the current board. Selecting a different playing mode starts a new game. Tap **?** for the rules and explanations. The board now lights up winning cells.

### Play offline on iPhone

**[Install in Scriptable](https://lolcaken.github.io/SecondHandFish/iphone/)** to store the game directly on your phone. Tap **Copy setup code**, paste it into a new Scriptable script called SecondHandFish, and run it once online. The script saves a local copy and reads it on every subsequent launch. You can also [download the ZIP](https://lolcaken.github.io/SecondHandFish/iphone/SecondHandFish-Home.zip) in Safari, extract it in Files, and open the bundled `.scriptable` file. Keep Scriptable installed.

For a Safari Home Screen installation without Scriptable, follow these steps.

1. While online, open [SecondHandFish in Safari](https://lolcaken.github.io/SecondHandFish/). If the link opened in another app, choose **Open in Safari**.
2. Tap **Share → Add to Home Screen**. Leave **Open as Web App** on if shown, then tap **Add**.
3. Open the new fish icon while still online. Tap **?** and wait for **Ready offline**. Safari and the Home Screen app can have separate storage.
4. Turn on Airplane Mode, turn Wi-Fi off and reopen the icon to check. **Vs engine**, **Watch**, **Analysis** and **Two players** all run on the phone.

This saves the game and Rust engine. Use **Position** to copy a position before closing if you want to resume a particular game. If iOS removes the site's storage, open the icon again while online. To update, launch online and close all existing app windows before reopening.

### What the engine knows

* Classic 3×3 always uses exact play. Every one of the 5,478 reachable positions has been checked against independent minimax, including the value after the engine's selected move. Perfect play from the start draws.
* The empty 4×4 K=4 board draws according to two independent full-depth searches. A generated book stores outcomes through four plies, so it can choose exact moves through ply four. From ply four a compact endgame solver can solve the remaining game within budget. A timeout falls back to iterative search.
* X has a verified winning opening on square boards for K=2 from 2×2, K=3 from 4×4 and K=4 from 6×6, through 32×32. Start empty and let the engine play first. The browser uses the strategy automatically. The [opening verifier](tests/exhaustive/openings.rs) checks every first reply and every later defense that can stop an immediate win or fork. See [the proof and its limits](docs/architecture.md#winning-as-x).
* Other positions use bounded search. A proven result applies to the current position. No claim of perfect play applies to unrestricted larger boards or Ultimate.
* **Unleashed** is the default and strongest search setting. Difficulty changes depth ceilings from 1 through 120 on searched positions. Tablebase hits keep their full strength at every level. The explicit Perfect setting is available on standard 3×3. Short time limits can prevent a full iteration.
* A move review compares the played move against alternatives. Brilliant rewards a unique winning continuation without a direct win or required block. Great marks a unique top move. Okay can preserve a draw. Miss gives up a win, and Blunder turns a playable position into a loss. Exact refers to the underlying outcomes. The labels are editorial judgments. Estimated reviews use a separate shallow search capped at 250 ms. Revisit earlier moves to review imported larger games.

## Build

Install rustup, a native linker and Git. The workspace pins stable Rust 1.90.0 and includes Cargo.lock.

```sh
cargo build --locked --workspace --release
./target/release/secondhandfish
```

On Windows use the MSVC C++ build tools and run `target\release\secondhandfish.exe`. For GNU cross-compilation install MinGW-w64, add the Rust target with `rustup target add x86_64-pc-windows-gnu` and pass `--target x86_64-pc-windows-gnu` to Cargo.

Try this session, waiting for bestmove before quitting.

```text
shf
isready
newgame 3 3 3
position startpos moves A1 B2 C3 A3
go
```

### Build the browser demo

```sh
rustup target add wasm32-unknown-unknown
cargo install wasm-pack --version 0.13.1 --locked
cargo install wasm-bindgen-cli --version 0.2.105 --locked
sh scripts/web.sh
python3 scripts/offline.py
python3 -m http.server 8100 -d web
```

Visit http://localhost:8100. The last step in `scripts/web.sh` generates `web/sw.js` with a versioned list of assets, including the Wasm binary. Run `python3 scripts/precache.py` again after editing static files. Offline installation requires HTTPS or localhost. The service worker waits until all assets match the build before activating. Run `node tests/integration/offline.cjs` with Playwright installed to test a fresh offline launch. The packed file is written to target/SecondHandFish.html. For GitHub Pages select GitHub Actions under Settings → Pages. The workflow tests pushes and pull requests, deploys main after both platforms and browser checks pass, and creates binary releases on v-prefixed tags. Authentication and a configured repository are required.

## Verify and extend

See [the SHF commands](docs/protocol.md), [search and limitations](docs/architecture.md), [measured results](docs/benchmarks.md), [contribution guide](CONTRIBUTING.md) and [license](LICENSE).

## Search settings

Thinking time accepts **0 ms** for an immediate move and supports longer searches than the old 60-second cap. In Analysis mode, **Unlimited analysis** removes the clock and uses the deepest search setting. Tap Pause to keep the latest completed results. Search can also stop when it solves the position or reaches its depth ceiling. Large custom boards scroll within the board area and use file labels A through IV.

**Large boards** · For sides above 32, type a square such as **IV256** and tap **Go** to highlight it. Tap the square to play. Use **Last move** to return to the action. Zoom out to see the whole board and tap a region to zoom back in. The engine searches these sizes selectively. The verified center strategy covers sizes through 32 only. Very large positions can take longer to initialize and move reviews may be unavailable within the search budget.

## Watch and replay

The numbered circles on the board match **Best lines** in the engine panel. Open the sliders and expand **Analysis settings** to choose how many lines to see. Turn on **Candidate moves** to see the rankings. A forced line may have just one. **Pause** holds the board while the current search finishes. **Resume** continues the game. **Watch** and **Vs engine** play moves as soon as the search finishes. Thinking time controls the search budget. **Replay** shows recorded moves one second apart.

With six or more in a row, matches stop when every possible line contains both X and O. In Analysis you can continue placing marks in a blocked position. The exact draw still holds.

**Replay** plays the recorded history in Analysis. **Key move** jumps back to just before the most serious reviewed mistake. **Latest** returns to the end of the recorded line. Playing a different move replaces the remaining moves. Use **Position → Copy position link** to share a replayable snapshot. Rules and moves are stored in the URL fragment. Anyone with the link can see them.

## Testing long games

The [benchmark report](docs/benchmarks.md#long-targets-and-defensive-search) includes paired results against the previous build and instructions for replaying the tests for two through ten in a row. Every recorded outcome is checked by a second implementation that reads only coordinates. Play strength depends on the board, starting side and search budget.

The browser bundles [Inter](web/assets/Inter-LICENSE.txt) under the SIL Open Font License.
