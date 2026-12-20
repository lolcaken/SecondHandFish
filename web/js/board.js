import { mark, icon } from "./icons.js";

// The board keeps stable buttons as the engine streams new lines. Updating
// the ranks should never interrupt a swipe or reset keyboard focus.
export function createBoard(get, letter, choose) {
  const grid = get("board"),
    surface = get("surface"),
    viewport = get("boardscroll");
  const zoom = get("zoom"),
    focus = get("focus"),
    dialog = get("focusmode");
  const article = document.querySelector("article"),
    section = article.parentNode;
  let width,
    height,
    previous = [],
    ranked = [],
    zoomed,
    anchor;
  const files = (i) => letter(i % width) + (1 + Math.floor(i / width));

  function size(center = false) {
    if (!width) return;
    const axis = large ? 29 : 21;
    const cells = Math.max(width, height);
    const room = Math.max(1, viewport.clientWidth - 2 * axis);
    const tall = dialog.open
      ? Math.max(120, window.innerHeight - 184)
      : Math.max(320, room);
    const unit = Math.min(room / width, tall / height);
    const canZoom = cells >= 10;
    const enlarged = canZoom && (zoomed ?? unit < 20);
    zoom.hidden = !canZoom;
    zoom.innerHTML = icon(enlarged ? "shrink" : "zoom");
    zoom.title = enlarged ? "Fit whole board" : "Zoom in";
    zoom.setAttribute("aria-label", zoom.title);
    zoom.setAttribute("aria-pressed", enlarged);
    const actual = enlarged ? Math.max(large ? 40 : 34, unit * 1.55) : unit;
    const boardWidth = width * actual;
    viewport.classList.toggle("oversized", enlarged);
    viewport.tabIndex = enlarged ? 0 : -1;
    surface.style.width = boardWidth + axis + "px";
    surface.style.setProperty("--axis", axis + "px");
    grid.classList.toggle("tiny", actual < 20);
    if (large) {
      unitPx = boardWidth / width;
      grid.classList.toggle("overview", !enlarged);
      grid.style.setProperty(
        "--blocks",
        1600 / width + "% " + 1600 / height + "%",
      );
      if (enlarged) {
        const x = ((anchor % width) + 0.5) * unitPx;
        const y = (Math.floor(anchor / width) + 0.5) * unitPx;
        const dx = (viewport.clientWidth - axis) / 2;
        const dy = (viewport.clientHeight - axis) / 2;
        if (center || Math.abs(viewport.scrollLeft + dx - x) > dx - unitPx / 2)
          viewport.scrollLeft = x - dx;
        if (center || Math.abs(viewport.scrollTop + dy - y) > dy - unitPx / 2)
          viewport.scrollTop = y - dy;
      }
      paint();
      return;
    }
    if (!enlarged || !grid.children.length) return;
    const cell = grid.children[anchor],
      rect = cell.getBoundingClientRect();
    const area = viewport.getBoundingClientRect();
    if (center || rect.left < area.left + axis || rect.right > area.right)
      viewport.scrollLeft +=
        rect.left - area.left + (rect.width - viewport.clientWidth - axis) / 2;
    if (center || rect.top < area.top || rect.bottom > area.bottom - axis)
      viewport.scrollTop +=
        rect.top - area.top + (rect.height - viewport.clientHeight + axis) / 2;
  }
  zoom.onclick = () => {
    zoomed = !viewport.classList.contains("oversized");
    size(true);
  };
  focus.onclick = () => {
    if (dialog.open) return dialog.close();
    dialog.append(article);
    dialog.showModal();
    focus.innerHTML = icon("collapse");
    focus.title = "Exit board view";
    focus.setAttribute("aria-label", focus.title);
    size(true);
  };
  dialog.onclose = () => {
    section.prepend(article);
    focus.innerHTML = icon("expand");
    focus.title = "Expand board";
    focus.setAttribute("aria-label", focus.title);
    size(true);
    focus.focus({ preventScroll: true });
  };
  dialog.onclick = (event) => {
    if (event.target === dialog) dialog.close();
  };
  let lastWidth;
  new ResizeObserver(() => {
    if (lastWidth !== viewport.clientWidth) {
      lastWidth = viewport.clientWidth;
      size(true);
    }
  }).observe(viewport);
  window.addEventListener("resize", () => size(true));

  // Keep only visible cells (plus a small scroll margin) in the DOM.
  let large, unitPx, view, destination;
  const visible = new Map(),
    hints = new Map();
  const square = get("square");
  function navigate(i) {
    destination = anchor = i;
    zoomed = true;
    square.value = files(i);
    square.blur();
    size(true);
  }
  get("locate").onclick = () => navigate(view.home);
  square.oninput = () => square.setCustomValidity("");
  get("navigate").onsubmit = (e) => {
    e.preventDefault();
    const match = /^([A-Z]{1,2})([1-9][0-9]{0,2})$/.exec(
      square.value.trim().toUpperCase(),
    );
    const x =
      match &&
      Array.from({ length: width }, (_, i) => letter(i)).indexOf(match[1]);
    if (!match || x < 0 || +match[2] > height) {
      square.setCustomValidity(
        "Enter a square from A1 to " + files(width * height - 1),
      );
      return square.reportValidity();
    }
    navigate((+match[2] - 1) * width + x);
  };
  grid.addEventListener("click", (e) => {
    if (!large || !grid.classList.contains("overview")) return;
    const rect = grid.getBoundingClientRect();
    const x = Math.min(width - 1, Math.floor((e.clientX - rect.left) / unitPx));
    const y = Math.min(height - 1, Math.floor((e.clientY - rect.top) / unitPx));
    navigate(y * width + x);
  });
  viewport.addEventListener(
    "scroll",
    () => {
      if (large) paint();
    },
    { passive: true },
  );
  function paint() {
    const overview = grid.classList.contains("overview");
    const left = Math.max(0, Math.floor(viewport.scrollLeft / unitPx) - 2);
    const top = Math.max(0, Math.floor(viewport.scrollTop / unitPx) - 2);
    const right = Math.min(
      width,
      left + Math.ceil(viewport.clientWidth / unitPx) + 5,
    );
    const bottom = Math.min(
      height,
      top + Math.ceil(viewport.clientHeight / unitPx) + 5,
    );
    const visibleFrom =
      Math.floor(viewport.scrollTop / unitPx) * width +
      Math.floor(viewport.scrollLeft / unitPx);
    const lastCol = Math.min(
      width - 1,
      Math.floor((viewport.scrollLeft + viewport.clientWidth - 30) / unitPx),
    );
    const lastRow = Math.min(
      height - 1,
      Math.floor((viewport.scrollTop + viewport.clientHeight - 31) / unitPx),
    );
    const region = overview
      ? "Tap to zoom"
      : files(visibleFrom) + "–" + files(lastRow * width + lastCol);
    if (get("region").textContent !== region)
      get("region").textContent = region;
    const needed = new Set();
    if (overview) {
      for (const i of view.moves) needed.add(i);
      for (const i of hints.keys()) needed.add(i);
    } else {
      for (let y = top; y < bottom; y++)
        for (let x = left; x < right; x++) needed.add(y * width + x);
    }
    for (const [i, el] of visible)
      if (!needed.has(i)) {
        el.remove();
        visible.delete(i);
      }
    for (const i of needed) {
      let el = visible.get(i);
      if (!el) {
        el = document.createElement("button");
        el.style.gridArea =
          1 + Math.floor(i / width) + " / " + (1 + (i % width));
        el.onclick = () => {
          if (!grid.classList.contains("overview")) choose(i);
        };
        visible.set(i, el);
        grid.append(el);
      }
      const v = view.cells[i],
        n = hints.get(i);
      const key = [
        v,
        n,
        i === view.moves.at(-1),
        i === destination,
        view.won.has(i),
        overview,
        view.locked,
      ].join("/");
      if (el.dataset.state === key) continue;
      el.dataset.state = key;
      el.ariaLabel = files(i) + (v ? " " + " XO"[v] : "");
      el.className = [
        v === 1 ? "cross" : v === 2 ? "ring" : "",
        i === view.moves.at(-1) ? "last" : "",
        view.won.has(i) ? "won" : "",
        i === destination ? "target" : "",
        n === 0 ? "best" : "",
      ].join(" ");
      el.innerHTML = v
        ? mark(v - 1)
        : n !== undefined
          ? '<span class="rank">' + (n + 1) + "</span>"
          : "";
      el.disabled = overview || view.locked || !!v;
    }
  }
  function clearRanks() {
    if (hints.size) {
      hints.clear();
      if (large) paint();
    }
    for (const el of ranked) {
      el.classList.remove("best");
      el.querySelector(".rank")?.remove();
    }
    ranked = [];
  }
  function rank(i, n) {
    if (large) {
      hints.set(i, n);
      paint();
      return;
    }
    const cell = grid.children[i];
    if (!n) cell.classList.add("best");
    const badge = document.createElement("span");
    badge.className = "rank";
    badge.textContent = n + 1;
    cell.append(badge);
    ranked.push(cell);
  }
  function draw(game, state, automatic) {
    clearRanks();
    const { w, h, moves, u } = game;
    const changed = w !== width || h !== height;
    if (changed) {
      width = w;
      height = h;
      zoomed = undefined;
      previous = [];
      grid.replaceChildren();
      visible.clear();
      large = Math.max(w, h) > 32;
      grid.classList.toggle("virtual", large);
      get("navigate").hidden = !large;
      square.value = "";
      square.setCustomValidity("");
      const buttons = document.createDocumentFragment();
      for (let i = 0; !large && i < w * h; i++) {
        const el = document.createElement("button");
        el.onclick = () => choose(i);
        buttons.append(el);
      }
      grid.append(buttons);
      grid.style.gridTemplate = "repeat(" + h + ",1fr) / repeat(" + w + ",1fr)";
      grid.style.aspectRatio = w + "/" + h;
      const labels = (id, length, name) => {
        const bar = get(id);
        bar.innerHTML = Array.from(
          { length },
          (_, i) => "<span>" + name(i) + "</span>",
        ).join("");
        bar.style.setProperty("--tracks", length);
      };
      labels("rows", h, (i) => i + 1);
      labels("cols", w, letter);
      grid.classList.toggle("tiles", Math.max(w, h) <= 6);
      grid.classList.toggle("classic", Math.max(w, h) <= 3);
    }
    if (large) {
      anchor = moves.at(-1) ?? Math.floor(h / 2) * w + Math.floor(w / 2);
      destination = undefined;
      view = {
        moves,
        cells: state.cells,
        won: new Set(state.winning),
        home: anchor,
        locked: automatic || !!state.result,
      };
      get("locate").textContent = moves.length ? "Last move" : "Center";
      size(changed || !moves.length);
      return;
    }
    const legal = new Set(state.legal),
      won = new Set(state.winning);
    grid.classList.toggle("next-o", state.turn === 1);
    grid.classList.toggle("ultimate", u);
    for (let i = 0; i < state.cells.length; i++) {
      const v = state.cells[i],
        el = grid.children[i];
      if (previous[i] !== v) {
        el.innerHTML = v ? mark(v - 1) : "";
        el.ariaLabel = files(i) + (v ? " " + " XO"[v] : "");
      }
      const sector =
        u && state.sectors[Math.floor(i / 27) * 3 + Math.floor((i % 9) / 3)];
      const classes = [
        v === 1 && "cross",
        v === 2 && "ring",
        moves.at(-1) === i && "last",
        won.has(i) && "won",
        u && !legal.has(i) && !v && "blocked",
        u && i % 3 === 2 && i % 9 !== 8 && "right-edge",
        u && Math.floor(i / 9) % 3 === 2 && i < 54 && "bottom-edge",
        sector && "sector-" + sector,
      ]
        .filter(Boolean)
        .join(" ");
      if (el.className !== classes) el.className = classes;
      const disabled = !legal.has(i) || automatic;
      if (el.disabled !== disabled) el.disabled = disabled;
    }
    previous = state.cells;
    anchor = moves.at(-1) ?? Math.floor(h / 2) * w + Math.floor(w / 2);
    size(changed || !moves.length);
  }
  return { draw, rank, clearRanks };
}
