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
    const axis = 21;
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
    const actual = enlarged ? Math.max(34, unit * 1.55) : unit;
    const boardWidth = Math.floor(width * actual);
    viewport.classList.toggle("oversized", enlarged);
    viewport.tabIndex = enlarged ? 0 : -1;
    surface.style.width = boardWidth + axis + "px";
    surface.style.setProperty("--axis", axis + "px");
    grid.classList.toggle("tiny", actual < 20);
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

  function clearRanks() {
    for (const el of ranked) {
      el.classList.remove("best");
      el.querySelector(".rank")?.remove();
    }
    ranked = [];
  }
  function rank(i, n) {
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
      const buttons = document.createDocumentFragment();
      for (let i = 0; i < w * h; i++) {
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
