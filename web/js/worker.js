import init, { Position } from "../wasm/shf_wasm.js";
const ready = init();
onmessage = async ({ data: { game: g, opt: o } }) => {
  try {
    await ready;
    const p = new Position(g.w, g.h, g.k, g.u, new Uint32Array(g.moves));
    const state = JSON.parse(p.state());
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
    const depth = [1, 2, 3, 4, 5, 7, 10, 60, 120, 9][o.level];
    const result = p.analyze(depth, o.ms, o.mb, o.pv, 4294967295, (s) =>
      send(s),
    );
    send(result, true);
    p.free();
  } catch (e) {
    postMessage({ error: String(e) });
  }
};
