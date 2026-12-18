# Contributing

Use the pinned toolchain and lockfile. Keep game rules, tactics, move selection and review grading in shf-core. Keep shf-reference independent. Use safe Rust. For rule fixes add the smallest reproducing move history and test undo as well as forward play.

Run `sh scripts/check.sh` for formatting, strict Clippy, debug and release tests, optimized build and Criterion. The release tests regenerate the 4×4 book and solve the starting position without the book. Regenerate the committed 3×3 image and run matches with `cargo run --release -p shf-tools`. An optional first argument is an earlier SHF executable, for example `cargo run --release -p shf-tools -- /path/to/secondhandfish`. This checks the previous-build margin and exits unsuccessfully below −2. Tactical failures and negative scores against random or the reference also fail. Check the tablebase diff before committing. Include nodes, wall time, openings, results and limits when proposing strength or speed changes.

For browser changes follow the README build steps, then serve web on port 8100. Install Playwright with `npm install --no-save playwright@1.55.1`. Set CHROME to your Chromium executable. Run `node tests/integration/browser.cjs` and `node tests/integration/mobile.cjs`. DEMO can override the target URL. The scripts cover native/WASM agreement, undo, cancellation, Ultimate routing, choosing O, local wins and narrow viewports. Check the updated screenshots before including them in a pull request.

Generated web/wasm and target files stay out of source control. Keep the shipped code and accompanying documentation under GPL-3.0-only.
