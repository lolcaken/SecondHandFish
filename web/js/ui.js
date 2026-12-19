import { cue, toggle } from "./audio.js";
const grades = new Map();
const gradesKey = (n) =>
  [game.w, game.h, game.k, game.u, ...game.moves.slice(0, n)].join(",");
const badges = {
  Brilliant: "!!",
  Great: "!",
  Best: "★",
  Excellent: "✓",
  Okay: "✓",
  Miss: "×",
  Mistake: "?",
  Inaccuracy: "?!",
  Blunder: "??",
};
function reviewCard(g) {
  const el = $("review");
  el.replaceChildren();
  if (!g) return;
  const bad = ["Blunder", "Mistake", "Miss", "Inaccuracy"].includes(g.label);
  const color = bad
    ? "var(--red)"
    : g.label === "Great"
      ? "var(--blue)"
      : "var(--green)";
  el.style.setProperty("--grade", color);
  el.innerHTML =
    name(game.moves.at(-1)) +
    " &nbsp; <b>" +
    badges[g.label] +
    " " +
    g.label +
    "</b> · " +
    (g.exact ? "Exact" : "Estimate") +
    "<small>" +
    g.reason +
    (bad ? " Try " + name(g.best) + "." : "") +
    "</small>";
}
import { mark, icon } from "./icons.js";
const $ = (id) => document.getElementById(id);
const presets = [3, 4, 5, 6, 7, 8, 10, 15, 19, 21, 25, 30, 32].map((w) => ({
  w,
  h: w,
  k: w === 3 ? 3 : w <= 6 ? 4 : 5,
  u: false,
}));
presets.push({ w: 9, h: 9, k: 3, u: true });
for (const p of presets)
  $("preset").add(new Option(p.u ? "Ultimate" : p.w + " × " + p.h));
$("preset").add(new Option("Custom…"));
let game = { ...presets[0], moves: [0, 4, 8, 6] },
  opt = {
    side: 0,
    mode: 0,
    level: 7,
    ms: 1500,
    unlimited: false,
    pv: 3,
    mb: 8,
    hints: true,
    showArrows: false,
    paused: false,
  };
const explanations = [
  "Play either side. Tap a suggested move to explore its line.",
  "You play {side}. The engine replies automatically. Use Undo to try a different move.",
  "Watch the ranked choices, or tap Predict to guess the engine’s next move.",
  "Take turns on this device. Move reviews appear after each turn.",
];
const modes = Array.from($("modes").children);
const describe = (i, side) => explanations[i].replace("{side}", "XO"[side]);
modes.forEach((btn, i) => {
  btn.onclick = () => {
    if (i === opt.mode) return;
    opt.mode = i;
    opt.paused = false;
    if (i === 0) run();
    else fresh();
  };
  $("instructions").insertAdjacentHTML(
    "beforeend",
    "<b>" + btn.textContent + "</b><p>" + describe(i, 0) + "</p>",
  );
});
$("help").onclick = () => $("guide").showModal();
function syncForm() {
  const m = $("mode").selectedIndex;
  $("modeText").textContent = describe(m, $("side").selectedIndex);
  $("side").parentElement.hidden = m !== 1;
  for (const key of ["level", "ms", "pv", "mb", "hints", "showArrows"]) {
    $(key).parentElement.hidden = m === 3;
  }
  $("unlimited").parentElement.hidden = m !== 0;
  $("ms").disabled = m === 0 && $("unlimited").checked;
  $("thinking-note").hidden = m === 3;
  $("thinking-note").textContent =
    m === 0
      ? "Use 0 for an instant result. Unlimited analysis runs until you pause or the search finishes."
      : "Use 0 for an instant move.";
  $("classicHint").hidden = m === 3;
  $("challengeStart").hidden = !starting || m !== 1;
  $("classicHint").textContent = state?.winningOpening
    ? "X can force a win from an empty board. Choose O to face the winning strategy."
    : game.w === 3 && game.h === 3 && game.k === 3
      ? "The engine plays perfectly at every level on this board."
      : "Unleashed has the highest search depth. More thinking time helps on larger boards.";
}
$("mode").onchange = $("side").onchange = $("unlimited").onchange = syncForm;
let redo = [],
  state,
  worker,
  timer,
  report;
const MAX_SIDE = 32;
const letter = (i) => (i >= 26 ? "A" : "") + String.fromCharCode(65 + (i % 26));
const name = (i) => letter(i % game.w) + (1 + Math.floor(i / game.w));
const auto = () =>
  opt.mode === 2 || (opt.mode === 1 && state.turn !== opt.side);
function fail(s) {
  $("error").textContent = s;
  setTimeout(() => ($("error").textContent = ""), 4000);
}
function valid(g) {
  if (
    !g ||
    !["w", "h", "k"].every(
      (k) => Number.isInteger(g[k]) && g[k] >= 1 && g[k] <= MAX_SIDE,
    ) ||
    typeof g.u !== "boolean" ||
    !Array.isArray(g.moves) ||
    g.moves.length > g.w * g.h ||
    !g.moves.every((i) => Number.isInteger(i) && i >= 0 && i < g.w * g.h)
  )
    throw Error("Invalid position");
}
let readyMove = false,
  predict = false,
  answer = null,
  hits = 0,
  attempts = 0,
  replaying = false;
const predicting = () =>
  opt.mode === 2 && predict && !state.result && answer === null;
function schedule() {
  clearTimeout(timer);
  if (replaying) {
    if (!redo.length) {
      replaying = false;
      $("replay").innerHTML = icon("play") + "Replay";
      return;
    }
    timer = setTimeout(() => jump(game.moves.length + 1, true), 1000);
  } else if (readyMove && auto() && !opt.paused && !predicting()) {
    const selected = report.lines[0].pv[0];
    timer = setTimeout(
      () => move(selected),
      opt.mode === 2 ? Number($("pace").value) : 550,
    );
  }
}
function controls() {
  const watch = opt.mode === 2 && !state.result;
  $("watchbar").hidden = !watch;
  $("hold").textContent = opt.paused ? "Resume" : "Pause";
  $("guess").setAttribute("aria-pressed", predict);
  $("step").disabled = !readyMove || predicting();
  $("step").textContent = !readyMove ? "Wait…" : "Step";
  $("challenge").hidden = !watch || !predict;
  if (watch && predict) {
    $("challenge").textContent =
      hits +
      "/" +
      attempts +
      " · " +
      (answer !== null
        ? answer
        : readyMove
          ? "Tap the move you think ranks first."
          : "Finding the best move…");
  }
  $("pause").innerHTML = icon(opt.paused ? "play" : "pause");
}
function choose(i) {
  if (!auto()) return move(i);
  if (!predicting() || !readyMove) return;
  const best = report.lines[0].pv[0];
  attempts++;
  if (i === best) hits++;
  answer =
    (i === best ? "Correct! " : "You chose " + name(i) + ". ") +
    "Top move " +
    name(best) +
    ". Tap Step.";
  opt.paused = true;
  display(true);
}
function run(next = game, sound = false, playing = false) {
  replaying = playing;
  readyMove = false;
  answer = null;
  if (opt.mode !== 2) predict = false;
  $("step").disabled = true;
  $("step").textContent = !readyMove ? "Wait…" : "Step";
  valid(next);
  clearTimeout(timer);
  worker?.terminate();
  const w = (worker = new Worker(new URL("./worker.js", import.meta.url), {
    type: "module",
  }));
  w.onerror = () => {
    if (w === worker) fail("Worker failed to start");
  };
  w.onmessage = ({ data: d }) => {
    if (worker !== w) return;
    if (d.error) {
      fail(d.error);
      if (next !== game) run();
      return;
    }
    if (d.history) {
      for (let i = 0; i < d.history.length; i++)
        grades.set(gradesKey(i + 1), d.history[i]);
      historyBadge();
      return;
    }
    if ("grade" in d) {
      if (sound) cue(state, d.grade?.label);
      if (d.grade) {
        grades.set(gradesKey(game.moves.length), d.grade);
        if (grades.size > 400) grades.delete(grades.keys().next().value);
        reviewCard(d.grade);
        historyBadge();
      }
      return;
    }
    if (d.state) {
      state = d.state;
      if (next !== game || !opt.paused) report = null;
      game = next;
      render();
      if (replaying) schedule();
    } else {
      report = d.report;
      readyMove = d.done;
      display(d.done);
      if (d.done && !replaying) schedule();
    }
  };
  w.postMessage({
    game: next,
    opt: { ...opt, paused: opt.mode === 2 ? false : opt.paused },
  });
}
function move(i) {
  redo = [];
  run({ ...game, moves: [...game.moves, i] }, true);
}
function fresh(p = game) {
  hits = attempts = 0;
  predict = false;
  redo = [];
  opt.paused = false;
  if (opt.level === 9 && !(p.w === 3 && p.h === 3 && p.k === 3)) opt.level = 7;
  run({ ...p, moves: [] });
}
function jump(n, playing = false) {
  const all = game.moves.concat(redo);
  redo = all.slice(n);
  if (opt.mode === 2 || opt.mode === 1)
    opt.paused = opt.mode === 2 || n % 2 !== opt.side;
  run({ ...game, moves: all.slice(0, n) }, false, playing);
}
function render() {
  const { w, h, k, u, moves } = game,
    n = moves.length;
  modes.forEach((btn, i) => btn.setAttribute("aria-pressed", i === opt.mode));
  $("explain").textContent =
    opt.mode === 1 && opt.side === 1 && state.winningOpening
      ? "You play O. From the center, X can force a win. How long can you hold out?"
      : describe(opt.mode, opt.side);
  $("title").textContent = u ? "Ultimate" : "Tic-Tac-Toe";
  const p = presets.findIndex(
    (a) => a.w === w && a.h === h && a.u === u,
  );
  $("preset").options[presets.length].textContent = p < 0 ? w + " × " + h : "Custom…";
  $("preset").selectedIndex = p < 0 ? presets.length : p;
  $("analysis").classList.toggle("active", !opt.mode);
  $("play").classList.toggle("active", opt.mode === 1);
  $("rule").disabled = u;
  $("rule").title = u ? "Ultimate rules" : "Change the winning length";
  $("rule").textContent = u ? "Win 3 sectors" : k + " in a row";
  $("turn").innerHTML = state.result
    ? ["", "X wins", "O wins", "Draw"][state.result]
    : mark(state.turn) +
      "XO"[state.turn] +
      (auto() ? " · Engine to move" : " to move");
  const surface = $("surface"),
    b = $("board");
  const large = Math.max(w, h) >= 19;
  $("boardscroll").classList.toggle("oversized", large);
  $("boardscroll").tabIndex = large ? 0 : -1;
  surface.style.width = large
    ? w * 28 + "px"
    : Math.min(100, (100 * w) / h) + "%";
  surface.style.aspectRatio = w + "/" + h;
  b.style.gridTemplate = "repeat(" + h + ",1fr) / repeat(" + w + ",1fr)";
  b.style.setProperty("--gap", Math.max(w, h) > 6 ? "1px" : "2px");
  $("rows").innerHTML = Array.from(
    { length: h },
    (_, i) => "<span>" + (i + 1) + "</span>",
  ).join("");
  $("cols").innerHTML = Array.from(
    { length: w },
    (_, i) => "<span>" + letter(i) + "</span>",
  ).join("");
  b.classList.toggle("tiles", Math.max(w, h) <= 6);
  b.replaceChildren();
  state.cells.forEach((v, i) => {
    let el = document.createElement("button"),
      legal = state.legal.includes(i);
    el.ariaLabel = name(i) + (v ? " " + " XO"[v] : "");
    if (v) el.innerHTML = mark(v - 1);
    if (moves.at(-1) === i) el.className = "last";
    if (u) {
      if (!legal && !v) el.classList.add("blocked");
      if (i % 3 === 2 && i % 9 !== 8)
        el.style.borderRight = "3px solid var(--grid)";
      if (Math.floor(i / 9) % 3 === 2 && i < 54)
        el.style.borderBottom = "3px solid var(--grid)";
      const sector =
        state.sectors[Math.floor(i / 27) * 3 + Math.floor((i % 9) / 3)];
      if (sector)
        el.style.background = [
          "",
          "var(--tint)",
          "color-mix(in srgb,var(--red) 18%,var(--bg))",
          "var(--bg)",
        ][sector];
    }
    if (state.winning?.includes(i)) el.classList.add("won");
    if (v) el.classList.add(v === 1 ? "cross" : "ring");
    el.disabled = !legal || auto();
    el.onclick = () => choose(i);
    b.append(el);
  });
  if (large) {
    const scroll = $("boardscroll");
    const cell = b.children[moves.at(-1) ?? Math.floor(h / 2) * w + Math.floor(w / 2)];
    const view = scroll.getBoundingClientRect();
    const box = cell.getBoundingClientRect();
    if (!n || box.left < view.left || box.right > view.right)
      scroll.scrollLeft += box.left + box.width / 2 - view.left - scroll.clientWidth / 2;
    if (!n || box.top < view.top || box.bottom > view.bottom)
      scroll.scrollTop += box.top + box.height / 2 - view.top - scroll.clientHeight / 2;
  }
  $("undo").disabled = $("back").disabled = !n;
  $("forward").disabled = !redo.length;
  $("count").textContent = n;
  const history = $("history");
  history.replaceChildren();
  moves.concat(redo).forEach((i, j) => {
    if (!(j % 2))
      history.insertAdjacentHTML(
        "beforeend",
        "<span>" + (1 + j / 2) + ".</span>",
      );
    const btn = document.createElement("button");
    btn.innerHTML =
      '<b class="' +
      (j % 2 ? "o" : "x") +
      '">' +
      "XO"[j % 2] +
      "</b>" +
      name(i);
    if (j + 1 === n) btn.className = "current";
    btn.onclick = () => jump(j + 1);
    history.append(btn);
  });
  $("playback").hidden = !(n + redo.length);
  $("replay").innerHTML =
    icon(replaying ? "pause" : "play") + (replaying ? "Stop" : "Replay");
  $("end").disabled = !redo.length;
  historyBadge();
  reviewCard(grades.get(gradesKey(n)));
  const current = history.querySelector(".current");
  if (current)
    history.scrollTop =
      current.offsetTop - history.offsetTop - history.clientHeight / 2 + 20;
  if (!moves.length)
    history.innerHTML =
      "<small>Moves will appear here after the first turn.</small>";

  $("pause").innerHTML = icon(opt.paused ? "play" : "pause");
  $("pause").disabled = !!state.result || opt.mode === 3;
  display(false);
}
function arrow(pv = []) {
  const svg = $("arrows"),
    w = game.w;
  svg.setAttribute("viewBox", "0 0 " + w * 100 + " " + game.h * 100);
  svg.innerHTML =
    '<defs><marker id="head" markerWidth="4" markerHeight="4" refX="3" refY="2" orient="auto"><path d="M0 0L4 2 0 4Z" fill="var(--green)"/></marker></defs>';
  if (!opt.showArrows) return;
  const pt = (i) => (i % w) * 100 + 50 + " " + (Math.floor(i / w) * 100 + 50);
  pv.slice(1, 4).forEach((i, j) =>
    svg.insertAdjacentHTML(
      "beforeend",
      '<path d="M' +
        pt(pv[j]) +
        "L" +
        pt(i) +
        '" stroke="var(--green)" opacity=".8" stroke-width="3" marker-end="url(#head)"/>',
    ),
  );
}
function display(done) {
  controls();
  if (opt.mode === 2)
    for (const i of state.legal)
      $("board").children[i].disabled = !(predicting() && readyMove);
  const r = predicting() ? null : report,
    lines = r?.lines || [],
    score = lines[0]?.score || 0,
    t = state.turn;
  const winner =
    state.result || (!r?.proof ? 0 : r.proof === 1 ? t + 1 : 2 - t);
  $("status").textContent = state.result
    ? "Finished"
    : opt.mode === 3
      ? "Local"
      : opt.paused
        ? "Paused"
        : !done
          ? "Searching"
          : game.w === 3 && game.h === 3 && game.k === 3
            ? "Tablebase"
            : "Complete";
  const top = lines[0]?.pv;
  $("advice").textContent = state.result
    ? "Game complete. Restart or step back to review."
    : top
      ? "Top move · " +
        name(top[0]) +
        (r.proof === 1 && top.length > 1 && game.w <= 4 && game.h <= 4
          ? "  ·  Win in " +
            Math.ceil(top.length / 2) +
            (top.length > 2 ? " moves" : " move")
          : "")
      : opt.paused
        ? "Resume to continue."
        : opt.mode === 3
          ? "Open Analysis to see suggested moves."
          : "Evaluating position…";
  $("verdict").innerHTML =
    (state.result
      ? ["", "X wins", "O wins", "Draw"][state.result]
      : winner === 3 || r?.proof === 0
        ? "Proven draw"
        : winner
          ? "Proven win for " + " XO"[winner]
          : r
            ? "Evaluation · " + "XO"[t]
            : opt.paused
              ? "Paused"
              : opt.mode === 3
                ? "Local match"
                : "Thinking…") +
    "<span>" +
    (r?.proof != null ? "Exact" : r ? (score > 0 ? "+" : "") + score : "") +
    "</span>";
  $("bar").style.width =
    (winner === 1
      ? 100
      : winner === 2
        ? 0
        : 50 + (t ? -1 : 1) * 46 * Math.tanh(score / 500)) + "%";
  $("stats").innerHTML = Object.entries({
    Depth: r?.depth,
    Nodes: r?.nodes,
    NPS: r?.ms ? r.nps : null,
    Time: r && (r.ms || "&lt;1") + " ms",
    Hash: r && r.hashfull / 10 + "%",
  })
    .map(
      ([k, v]) =>
        "<div>" +
        k +
        "<b>" +
        (v?.toLocaleString("en-US") ?? "–") +
        "</b></div>",
    )
    .join("");
  $("multi").textContent = lines.length + " / " + opt.pv;
  $("lines").parentElement.hidden = !lines.length;
  $("lines").replaceChildren();
  Array.from($("board").children).forEach((el) => {
    el.classList.remove("best");
    el.style.boxShadow = "";
    el.querySelector(".rank")?.remove();
  });
  lines.forEach(({ score, pv }, j) => {
    const btn = document.createElement("button");
    btn.className = "line";
    const s =
      Math.abs(score) > 500000
        ? score > 0
          ? r.proof === null
            ? "~Win"
            : "Win"
          : r.proof === null
            ? "~Loss"
            : "Loss"
        : score === 0 && r.proof === 0
          ? "Draw"
          : String(score);
    btn.innerHTML =
      j +
      1 +
      '<strong class="' +
      (score > 0 ? "x" : score < 0 ? "o" : "") +
      '">' +
      s +
      "</strong><span>" +
      pv
        .map(
          (cell, index) =>
            '<em class="' +
            ((index + t) % 2 ? "o" : "x") +
            '">' +
            name(cell) +
            "</em>",
        )
        .join(" ") +
      "</span>";
    btn.disabled = auto();
    btn.onclick = () => move(pv[0]);
    btn.onmouseenter = () => arrow(pv);
    btn.onmouseleave = () => arrow(lines[0].pv);
    $("lines").append(btn);
    if (opt.hints && opt.mode !== 3) {
      const cell = $("board").children[pv[0]];
      if (!j) cell.classList.add("best");
      cell.innerHTML = '<span class="rank">' + (j + 1) + "</span>";
    }
  });
  arrow(lines[0]?.pv);
}
$("undo").onclick = () => {
  const n = game.moves.length;
  jump(Math.max(0, n - (opt.mode === 1 && n % 2 === opt.side ? 2 : 1)));
};
$("back").onclick = () => jump(game.moves.length - 1);
$("forward").onclick = () => jump(game.moves.length + 1);
let starting = false;
$("restart").onclick = () => fresh();
$("reset").onclick = () => {
  starting = true;
  $("settings").click();
  $("mode").selectedIndex = opt.mode || 1;
  syncForm();
};
$("analysis").onclick = () => {
  opt.mode = 0;
  opt.paused = false;
  run();
};
$("play").onclick = () => {
  if (opt.mode !== 1) {
    opt.mode = 1;
    fresh();
  } else $("settings").click();
};
$("pause").onclick = () => {
  opt.paused = !opt.paused;
  if (opt.mode === 2) {
    replaying = false;
    $("replay").innerHTML = icon("play") + "Replay";
    if (!opt.paused && predict) predict = false;
    display(readyMove);
    schedule();
  } else run();
};
try {
  document.body.classList.toggle("light", localStorage.shfTheme === "light");
} catch {}
$("theme").onclick = () => {
  const light = document.body.classList.toggle("light");
  try {
    localStorage.shfTheme = light ? "light" : "dark";
  } catch {}
};
$("preset").onchange = () => {
  let p = presets[$("preset").selectedIndex];
  if (p) fresh(p);
  else editBoard();
};
function targetNote() {
  const max = Math.max(+$("width").value, +$("height").value);
  $("length").max = Math.max(2, max);
  const k = +$("length").value;
  $("length").setCustomValidity(k > max ? "Choose a target that fits the board." : "");
  $("target-note").textContent =
    k >= 2 && k <= max && Number.isInteger(k)
      ? "First to line up " + k + " Xs or " + k + " Os wins. Horizontal, vertical and diagonal lines count."
      : "Choose a target from 2 to the longest side of your board.";
}
function editBoard() {
  $("width").value = game.w;
  $("height").value = game.h;
  $("length").value = game.k;
  targetNote();
  $("custom").showModal();
}
$("rule").onclick = editBoard;
$("dimensions").oninput = targetNote;
$("custom").onclose = () => {
  if (state) render();
};
$("dimensions").onsubmit = (e) => {
  e.preventDefault();
  const w = +$("width").value,
    h = +$("height").value,
    k = +$("length").value;
  $("custom").close();
  fresh({ w, h, k, u: false });
};
document
  .querySelectorAll("input[type=number]")
  .forEach((el) => (el.required = true));
document
  .querySelectorAll(".cancel")
  .forEach((b) => (b.onclick = () => b.closest("dialog").close()));
$("config").onclose = () => {
  starting = false;
};
$("settings").onclick = () => {
  $("config").querySelector("h2").textContent = starting
    ? "New game"
    : "Game & engine";
  $("options").querySelector(".primary").textContent = starting
    ? "Start game"
    : "Apply";
  for (const [k, v] of Object.entries(opt))
    if ($(k))
      $(k)[
        typeof v === "boolean"
          ? "checked"
          : $(k).tagName === "SELECT"
            ? "selectedIndex"
            : "value"
      ] = v;
  $("level").options[9].disabled = game.w !== 3 || game.h !== 3 || game.k !== 3;
  syncForm();
  $("config").showModal();
};
$("options").onsubmit = (e) => {
  e.preventDefault();
  for (const k in opt)
    if ($(k))
      opt[k] =
        typeof opt[k] === "boolean"
          ? $(k).checked
          : $(k).tagName === "SELECT"
            ? $(k).selectedIndex
            : +$(k).value;
  opt.paused = false;
  const start = starting;
  $("config").close();
  if (start) fresh();
  else run();
};
$("transfer").onclick = () => {
  $("linknote").textContent = "";
  $("json").value = JSON.stringify(game);
  $("exchange").showModal();
};
$("copy").onclick = async () => {
  try {
    await navigator.clipboard.writeText($("json").value);
  } catch {
    $("json").select();
  }
};
$("load").onclick = () => {
  try {
    const { w, h, k, u, moves } = JSON.parse($("json").value);
    run({ w, h, k, u, moves });
    redo = [];
    $("exchange").close();
  } catch {
    alert("Invalid position");
  }
};
$("hold").onclick = () => $("pause").click();
$("pace").onchange = schedule;
$("step").onclick = () => {
  if (!readyMove || predicting()) return;
  opt.paused = true;
  move(report.lines[0].pv[0]);
};
$("guess").onclick = () => {
  predict = !predict;
  answer = null;
  opt.paused = true;
  replaying = false;
  clearTimeout(timer);
  display(readyMove);
};
$("replay").onclick = () => {
  opt.mode = 0;
  opt.paused = false;
  jump(replaying ? game.moves.length : 0, !replaying);
};
$("end").onclick = () => jump(game.moves.length + redo.length);
$("mistake").onclick = () => {
  const all = game.moves.concat(redo);
  const errors = all.map(
    (_, i) =>
      grades.get(
        [game.w, game.h, game.k, game.u, ...all.slice(0, i + 1)].join(","),
      )?.label,
  );
  for (const label of ["Blunder", "Miss", "Mistake", "Inaccuracy"]) {
    const i = errors.indexOf(label);
    if (i >= 0) {
      opt.mode = 0;
      opt.paused = false;
      jump(i);
      $("surface").scrollIntoView({ block: "center" });
      return;
    }
  }
  fail("No mistakes found in the reviewed moves.");
};
$("sharelink").onclick = async () => {
  const url = new URL(
    location.protocol === "file:"
      ? "https://lolcaken.github.io/SecondHandFish/"
      : location.href,
  );
  url.search = "";
  url.hash = "position=" + btoa(JSON.stringify(game));
  try {
    await navigator.clipboard.writeText(url.href);
    $("linknote").textContent = "Link copied. Opens in Analysis.";
  } catch {
    $("linknote").textContent = url.href;
  }
};
function challengeGame(size) {
  opt.mode = 1;
  opt.side = 1;
  opt.level = 8;
  fresh({ w: size, h: size, k: 4, u: false });
}
$("challengeStart").onclick = () => {
  $("config").close();
  challengeGame(19);
};
const challengeSize = Number(new URLSearchParams(location.search).get("challenge"));
if (location.hash.startsWith("#position=")) {
  try {
    if (location.hash.length > 8192) throw Error();
    const { w, h, k, u, moves } = JSON.parse(atob(location.hash.slice(10)));
    run({ w, h, k, u, moves });
  } catch {
    fail("Invalid position link");
    run();
  }
} else if (Number.isInteger(challengeSize) && challengeSize >= 6 && challengeSize <= MAX_SIDE) {
  challengeGame(challengeSize);
} else run();

function historyBadge() {
  $("history")
    .querySelectorAll("button")
    .forEach((btn, i) => {
      if (i >= game.moves.length || btn.querySelector("em")) return;
      const g = grades.get(gradesKey(i + 1));
      if (!g) return;
      btn.title = g.label + " · " + g.reason;
      btn.style.setProperty(
        "--grade",
        ["Blunder", "Miss", "Mistake", "Inaccuracy"].includes(g.label)
          ? "var(--red)"
          : "var(--green)",
      );
      btn.insertAdjacentHTML("beforeend", "<em>" + badges[g.label] + "</em>");
    });
}
$("sound").onclick = () =>
  ($("sound").innerHTML = icon(toggle() ? "sound" : "mute"));
