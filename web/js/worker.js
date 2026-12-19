import init, { Position } from "../wasm/shf_wasm.js";
const ready = init();
onmessage = async ({ data: { game: g, opt: o } }) => {
  try {
    await ready;
    const p = new Position(g.w, g.h, g.k, g.u, new Uint32Array(g.moves));
    const state = JSON.parse(p.state());
    // In a match we can end a dead draw immediately. Analysis stays
    // editable, including moves from a full imported score sheet.
    if (state.blockedDraw && o.mode !== 0) {
      state.result = 3;
      state.legal = [];
    }
    postMessage({ state });
    if (g.moves.length) postMessage({ grade: JSON.parse(p.grade()) });
    if (g.w === 3 && g.h === 3 && g.k === 3) {
      const history = [];
      for (let n = 1; n < g.moves.length; n++) {
        const prev = new Position(
          3,
          3,
          3,
          false,
          new Uint32Array(g.moves.slice(0, n)),
        );
        history.push(JSON.parse(prev.grade()));
        prev.free();
      }
      postMessage({ history });
    }
    if (state.result || o.paused || o.mode === 3) {
      p.free();
      return;
    }
    const send = (s, done = false) =>
      postMessage({ report: JSON.parse(s), done });
    const unlimited = o.mode === 0 && o.unlimited;
    const depth = unlimited ? 120 : [1, 2, 3, 4, 5, 7, 10, 60, 120, 9][o.level];
    const time = unlimited ? Infinity : o.ms;
    const result = p.analyze(depth, time, o.mb, o.pv, Infinity, (s) => send(s));
    send(result, true);
    p.free();
  } catch (e) {
    postMessage({ error: String(e) });
  }
};
