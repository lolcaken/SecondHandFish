# SecondHandFish

**Three squares ahead.** A Rust Tic-Tac-Toe and Gomoku engine with exact solving, tactical search, WebAssembly and interactive position analysis. GPL-3.0-only.

![SecondHandFish reviewing an X and O position](docs/demo.png)

## Play

**[Play in your browser](https://lolcaken.github.io/SecondHandFish/)** · [Mobile screenshot](docs/mobile.png) · [Benchmark report](docs/benchmarks.md)

On your phone, tap **Play** for an empty board or **New game** to play as O. Tap a square to move. Scroll down for the evaluation, engine lines and move review. Tap the left and right arrows to replay the game. The sound button is beside the theme and settings buttons. Pinch to zoom in on larger grids.

Open the packaged **SecondHandFish.html** in a modern browser. If local module workers are restricted, serve its folder with `python3 -m http.server 8100` and visit the file through localhost. No external services, fonts or audio files are needed.

The demo opens on a 3×3 tactic. Press **Play** to face the engine from an empty board. **New game** lets you choose X or O, local two-player, engine matches or analysis. The sliders icon opens the same settings without resetting the position. Click a variation to play it, step through history to review moves or start a new branch, and use the sound icon to mute cues. The arrow option connects successive moves in a variation. Hover over a line to trace it.

The size menu offers 3×3 with K=3, sizes 4–6 with K=4 and sizes 7, 8, 10, 15 and 19 with K=5. Custom sides range from 1 to 19 and K from 2 through the longer side. Freestyle wins include overlines. Ultimate uses a 9×9 grid. Your cell within a sector selects the next sector. Closed destinations allow free choice. Win three sectors in a line.

**Position** copies or imports JSON. For example, `{"w":3,"h":3,"k":3,"u":false,"moves":[0,4,8,6]}` uses zero-based row-major cells. Ultimate requires 9, 9, 3 and true. Rust replays every move before accepting an import.

### What the engine knows

* Classic 3×3 always uses exact play. Every one of the 5,478 reachable positions has been checked against independent minimax, including the value after the engine's selected move. Perfect play from the start draws.
* The empty 4×4 K=4 board draws according to two independent full-depth searches. A generated book stores outcomes through four plies, so it can choose exact moves through ply four. Later moves are subject to search limits.
* Other positions use bounded search. A proven result applies to the current position. No claim of perfect play applies to unrestricted larger boards or Ultimate.
* Difficulty changes depth ceilings from 1 through 120 on searched positions. Tablebase hits keep their full strength at every level. The explicit Perfect setting is available on standard 3×3. Short time limits can prevent a full iteration.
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

Visit http://localhost:8100. The packed file is written to target/SecondHandFish.html. For GitHub Pages select GitHub Actions under Settings → Pages. The workflow tests pushes and pull requests, deploys main after both platforms and browser checks pass, and creates binary releases on v-prefixed tags. Authentication and a configured repository are required.

## Verify and extend

See [the SHF commands](docs/protocol.md), [search and limitations](docs/architecture.md), [measured results](docs/benchmarks.md), [contribution guide](CONTRIBUTING.md) and [license](LICENSE).
