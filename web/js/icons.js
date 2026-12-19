const paths = {
  grid: "M3 3h18v18H3zM9 3v18m6-18v18M3 9h18M3 15h18",
  expand:
    "M3 9V4a1 1 0 0 1 1-1h5m6 0h5a1 1 0 0 1 1 1v5m0 6v5a1 1 0 0 1-1 1h-5m-6 0H4a1 1 0 0 1-1-1v-5",
  collapse: "M9 3v6H3m18 0h-6V3M3 15h6v6m6 0v-6h6",
  zoom: "M18 10.5a7.5 7.5 0 1 1-15 0 7.5 7.5 0 1 1 15 0M16 16l5 5M7 10.5h7m-3.5-3.5v7",
  shrink: "M18 10.5a7.5 7.5 0 1 1-15 0 7.5 7.5 0 1 1 15 0M16 16l5 5M7 10.5h7",
  end: "M6 5l7 7-7 7M18 5v14",
  key: "M13 2L3 14h8l-1 8 11-13h-9Z",
  moon: "M20 15A9 9 0 0 1 9 4a9 9 0 1 0 11 11Z",
  check: "M22 12a10 10 0 1 1-20 0 10 10 0 1 1 20 0M7.8 12.3l2.8 2.8 5.7-6",
  help: "M22 12a10 10 0 1 1-20 0 10 10 0 1 1 20 0M9 9a3 3 0 1 1 4 3q-1 .4-1 2M12 17v.2",
  watch: "M2 12Q12 -3 22 12Q12 27 2 12ZM15 12a3 3 0 1 1-6 0 3 3 0 1 1 6 0",
  local:
    "M10 8a3 3 0 1 1-6 0 3 3 0 1 1 6 0M20 8a3 3 0 1 1-6 0 3 3 0 1 1 6 0M1 19q6-11 12 0M13 15q6-4 10 4",
  sound: "M3 9h4l5-5v16l-5-5H3zM16 8q4 4 0 8M19 5q7 7 0 14",
  mute: "M3 9h4l5-5v16l-5-5H3zM16 9l6 6m0-6-6 6",
  play: "M6 4L20 12 6 20Z",
  pulse: "M1 12H6L10 3 14 21 18 12H23",
  sun: "M17 12a5 5 0 1 1-10 0 5 5 0 1 1 10 0M12 1v2m0 18v2M1 12h2m18 0h2M4 4l2 2m12 12 2 2M4 20l2-2M18 6l2-2",
  settings:
    "M3 6h4m4 0h10M3 18h10m4 0h4M9 4a2 2 0 1 0 .1 0M15 16a2 2 0 1 0 .1 0",
  plus: "M12 4v16M4 12h16",
  undo: "M9 4L3 10l6 6M3 10h12q7 0 6 10",
  restart: "M3 4v6h6M3 10a9 9 0 1 1 1 7",
  share: "M5 10H3v11h18V10h-2M12 15V2m-5 5 5-5 5 5",
  cpu: "M5 5h14v14H5zM9 9h6v6H9zM9 2v3m6-3v3M9 19v3m6-3v3M2 9h3m-3 6h3m14-6h3m-3 6h3",
  pause: "M8 5v14M16 5v14",
  history: "M3 4v6h6M3 10a9 9 0 1 1 1 7M12 7v6l4 2",
  left: "M15 5l-7 7 7 7",
  right: "M9 5l7 7-7 7",
};
export const icon = (k) =>
  '<svg class="icon" viewBox="0 0 24 24" stroke="currentColor" fill="none" stroke-linejoin="round" stroke-width="1.8" stroke-linecap="round"><path d="' +
  paths[k] +
  '"/></svg>';
document
  .querySelectorAll("[data-i]")
  .forEach((e) => e.insertAdjacentHTML("afterbegin", icon(e.dataset.i)));
export const mark = (t) =>
  '<svg class="mark ' +
  (t ? "o" : "x") +
  '" viewBox="0 0 100 100" fill="none" stroke="currentColor" stroke-width="13" stroke-linecap="round">' +
  (t
    ? '<circle cx="50" cy="50" r="39"/>'
    : '<path d="M16 16L84 84M16 84L84 16"/>') +
  "</svg>";
