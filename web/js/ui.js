import { mark, icon } from "./icons.js";
import { createBoard } from "./board.js";
import { cue, toggle } from "./audio.js";
// Keep only reviews on this branch. Shared prefixes survive undo and replay.
const grades = [];
let branch = [];
function switchBranch(next) {
  let prefix = 0;
  const all = next.moves.concat(redo);
  if (
    game.w === next.w &&
    game.h === next.h &&
    game.k === next.k &&
    game.u === next.u
  ) {
    while (prefix < all.length && all[prefix] === branch[prefix]) prefix++;
  }
  grades.length = prefix;
  branch = all;
}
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
    " <b>" +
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
const $ = (id) => document.getElementById(id);
const presets = [
  3, 4, 5, 6, 7, 8, 10, 15, 19, 21, 25, 30, 32, 48, 64, 96, 128, 192, 256,
].map((w) => ({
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
    level: 8,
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
  "The engine plays both sides. Each move appears as soon as the search ends. Pause to inspect the board.",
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
  $("advanced").hidden = m === 3;
  $("classicHint").hidden = m === 3;
  $("challengeStart").hidden = !starting || m !== 1;
  $("classicHint").textContent = state?.winningOpening
    ? "X can force a win from an empty board. Choose O to face the winning strategy."
    : game.w === 3 && game.h === 3 && game.k === 3
      ? "Perfect play at every level. Unleashed is strongest on larger boards."
      : "Unleashed has the highest search depth. More thinking time helps on larger boards.";
}
$("mode").onchange = $("side").onchange = $("unlimited").onchange = syncForm;
let redo = [],
  state,
  worker,
  replayTimer,
  report;
const MAX_SIDE = 256;
const letter = (i) =>
  (i >= 26 ? String.fromCharCode(64 + Math.floor(i / 26)) : "") +
  String.fromCharCode(65 + (i % 26));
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
  replaying = false,
  pending = false;
const boardView = createBoard($, letter, (i) => {
  if (!auto() && state.legal.includes(i)) move(i);
});
document.querySelectorAll("button[aria-label]").forEach((btn) => {
  btn.title = btn.getAttribute("aria-label");
});
function scheduleReplay() {
  if (!redo.length) {
    replaying = false;
    $("replay").innerHTML = icon("play");
    return;
  }
  replayTimer = setTimeout(() => jump(game.moves.length + 1, true), 1000);
}
function playReadyMove() {
  if (readyMove && auto() && !opt.paused) move(report.lines[0].pv[0]);
}
function controls() {
  const watch = opt.mode === 2 && !state.result;
  $("hold").hidden = !watch;
  const action = opt.paused ? "play" : "pause";
  $("hold").innerHTML = icon(action) + (opt.paused ? "Resume" : "Pause");
  $("pause").hidden =
    opt.mode === 2 ||
    opt.mode === 3 ||
    !!state.result ||
    (readyMove && opt.mode === 0 && !opt.paused);
  $("pause").innerHTML = icon(action);
  $("pause").title = opt.paused ? "Resume analysis" : "Pause analysis";
}
function run(next = game, sound = false, playing = false) {
  valid(next);
  replaying = playing;
  pending = true;
  clearTimeout(replayTimer);
  // Reuse an initialized engine only after its final report. Cancel active
  // searches by replacing the worker so late replies cannot affect the game.
  if (!readyMove) {
    worker?.terminate();
    worker = new Worker(new URL("./worker.js", import.meta.url), {
      type: "module",
    });
  }
  readyMove = false;
  const w = worker;
  w.onerror = () => {
    if (w === worker) {
      pending = false;
      fail("Worker failed to start");
    }
  };
  w.onmessage = ({ data: d }) => {
    if (worker !== w) return;
    if (d.error) {
      pending = false;
      fail(d.error);
      if (next !== game) run();
      return;
    }
    if (d.history) {
      for (let i = 0; i < d.history.length; i++) grades[i] = d.history[i];
      historyBadge();
      return;
    }
    if ("grade" in d) {
      if (sound) cue(state, d.grade?.label);
      if (d.grade) {
        grades[game.moves.length - 1] = d.grade;
        reviewCard(d.grade);
        historyBadge();
      }
      return;
    }
    if (d.state) {
      pending = false;
      state = d.state;
      if (next !== game || !opt.paused) report = null;
      switchBranch(next);
      game = next;
      render();
      if (replaying) scheduleReplay();
    } else {
      report = d.report;
      readyMove = d.done;
      display(d.done);
      if (d.done && !replaying) playReadyMove();
    }
  };
  w.postMessage({
    game: next,
    opt: { ...opt, paused: opt.mode === 2 ? false : opt.paused },
  });
}
function move(i) {
  if (pending || !state.legal.includes(i)) return;
  redo = [];
  run({ ...game, moves: [...game.moves, i] }, true);
}
function fresh(p = game) {
  redo = [];
  opt.paused = false;
  if (opt.level === 9 && !(p.w === 3 && p.h === 3 && p.k === 3)) opt.level = 8;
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
  const p = presets.findIndex((a) => a.w === w && a.h === h && a.u === u);
  $("preset").options[presets.length].textContent =
    p < 0 ? w + " × " + h : "Custom…";
  $("preset").selectedIndex = p < 0 ? presets.length : p;
  $("analysis").classList.toggle("active", !opt.mode);
  $("play").classList.toggle("active", opt.mode === 1);
  $("rule").disabled = u;
  $("rule").title = u ? "Ultimate rules" : "Change the winning length";
  $("rule").textContent = u ? "Win 3 sectors" : k + " in a row";
  $("turn").innerHTML = state.result
    ? ["", "X wins", "O wins", "Draw"][state.result]
    : mark(state.turn) +
      (opt.mode === 1
        ? auto()
          ? "Engine to move"
          : "Your move"
        : opt.mode === 2
          ? "#" + (n + 1)
          : "XO"[state.turn] + " to move");
  $("turn").setAttribute(
    "aria-label",
    state.result
      ? $("turn").textContent
      : "XO"[state.turn] + " to move, move " + (n + 1),
  );
  document
    .querySelector("aside")
    .classList.toggle(
      "review-first",
      opt.mode === 1 || opt.mode === 3 || !!state.result,
    );
  $("ply").textContent = state.result ? n + " moves" : "Move " + (n + 1);
  $("ply").hidden = opt.mode === 2 && !state.result;
  boardView.draw(game, state, auto());
  $("undo").disabled = $("back").disabled = !n;
  $("forward").disabled = !redo.length;
  $("count").textContent = n;
  const history = $("history");
  // Retain unchanged move buttons when a new move arrives, especially
  // for long games and replays. Never leave stale grades on a new branch.
  history.querySelector("small")?.remove();
  const buttons = history.querySelectorAll("button");
  let common = 0;
  while (
    common < buttons.length &&
    common < branch.length &&
    buttons[common].dataset.square === name(branch[common])
  ) {
    const btn = buttons[common];
    btn.classList.toggle("current", common + 1 === n);
    if (common >= n || !grades[common]) {
      btn.querySelector("em")?.remove();
      btn.removeAttribute("title");
    }
    common++;
  }
  const keep = common + Math.ceil(common / 2);
  while (history.childElementCount > keep) history.lastElementChild.remove();
  for (let j = common; j < branch.length; j++) {
    const i = branch[j];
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
    btn.dataset.square = name(i);
    history.append(btn);
  }
  $("playback").hidden = !(n + redo.length);
  $("replay").innerHTML = icon(replaying ? "pause" : "play");
  $("replay").title = replaying ? "Stop replay" : "Replay moves";
  $("replay").setAttribute("aria-label", $("replay").title);
  $("end").disabled = !redo.length;
  historyBadge();
  reviewCard(grades[n - 1]);
  const current = history.querySelector(".current");
  if (current)
    history.scrollTop =
      current.offsetTop - history.offsetTop - history.clientHeight / 2 + 20;
  if (!moves.length && !redo.length)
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
  const r = report,
    lines = r?.lines || [],
    score = lines[0]?.score || 0,
    t = state.turn;
  const winner =
    state.result || (!r?.proof ? 0 : r.proof === 1 ? t + 1 : 2 - t);
  $("status").classList.toggle(
    "live",
    !done && !opt.paused && !state.result && opt.mode !== 3,
  );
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
  $("advice").textContent = state.blockedDraw
    ? "Every possible line is blocked."
    : state.result
      ? "Game complete. Choose a move in history to review."
      : top
        ? "Top move · " +
          name(top[0]) +
          (r.proof === 1 &&
          top.length > 1 &&
          ((game.w === 4 && game.h === 4 && game.k === 4) ||
            (game.w === 3 && game.h === 3 && game.k === 3))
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
    (r?.proof != null ? '<span class="exact">' : "<span>") +
    (r?.proof != null
      ? icon("check") + "Exact"
      : r
        ? Math.abs(score) > 500000
          ? score > 0
            ? "Likely win"
            : "Likely loss"
          : (score > 0 ? "+" : "") + score
        : "") +
    "</span>";
  $("bar").style.width =
    (winner === 1
      ? 100
      : winner === 2
        ? 0
        : 50 + (t ? -1 : 1) * 46 * Math.tanh(score / 500)) + "%";
  $("stats").hidden = !!state.result || opt.mode === 3;
  $("stats").innerHTML = Object.entries({
    Depth: r?.depth,
    Nodes: r?.nodes,
    NPS: r?.nps
      ? Intl.NumberFormat("en", {
          notation: "compact",
          maximumFractionDigits: 1,
        }).format(r.nps)
      : null,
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
  boardView.clearRanks();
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
      '<span class="rank">' +
      (j + 1) +
      '</span><span class="moves">' +
      pv
        .map(
          (cell, index) =>
            "<em>" + mark((index + t) % 2) + name(cell) + "</em>",
        )
        .join("") +
      '</span><strong class="' +
      (score > 0 ? "positive" : score < 0 ? "negative" : "") +
      '">' +
      s +
      "</strong>";
    btn.disabled = auto();
    btn.onclick = () => move(pv[0]);
    btn.onmouseenter = () => arrow(pv);
    btn.onmouseleave = () => arrow(lines[0].pv);
    $("lines").append(btn);
    if (opt.hints && opt.mode !== 3) boardView.rank(pv[0], j);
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
    $("replay").innerHTML = icon("play");
    display(readyMove);
    playReadyMove();
  } else run();
};
try {
  document.body.classList.toggle("light", localStorage.shfTheme === "light");
} catch {}
$("theme").innerHTML = icon(
  document.body.classList.contains("light") ? "moon" : "sun",
);
$("theme").onclick = () => {
  const light = document.body.classList.toggle("light");
  $("theme").innerHTML = icon(light ? "moon" : "sun");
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
  $("length").setCustomValidity(
    k > max ? "Choose a target that fits the board." : "",
  );
  $("target-note").textContent =
    k >= 2 && k <= max && Number.isInteger(k)
      ? "First to line up " +
        k +
        " Xs or " +
        k +
        " Os wins. Horizontal, vertical and diagonal lines count."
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
$("replay").onclick = () => {
  opt.mode = 0;
  opt.paused = false;
  jump(replaying ? game.moves.length : 0, !replaying);
};
$("end").onclick = () => jump(game.moves.length + redo.length);
$("mistake").onclick = () => {
  const errors = grades.slice(0, game.moves.length).map((g) => g?.label);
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
const challengeSize = Number(
  new URLSearchParams(location.search).get("challenge"),
);
if (location.hash.startsWith("#position=")) {
  try {
    if (location.hash.length > 600000) throw Error();
    const { w, h, k, u, moves } = JSON.parse(atob(location.hash.slice(10)));
    run({ w, h, k, u, moves });
  } catch {
    fail("Invalid position link");
    run();
  }
} else if (
  Number.isInteger(challengeSize) &&
  challengeSize >= 6 &&
  challengeSize <= MAX_SIDE
) {
  challengeGame(challengeSize);
} else run();

function historyBadge() {
  $("mistake").hidden = true;
  $("history")
    .querySelectorAll("button")
    .forEach((btn, i) => {
      if (i >= game.moves.length) return;
      const g = grades[i];
      if (!g) return;
      if (["Blunder", "Miss", "Mistake", "Inaccuracy"].includes(g.label))
        $("mistake").hidden = false;
      if (btn.querySelector("em")) return;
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
