// Original short envelopes, unlocked by a user gesture.
let ctx,
  enabled = true;
document.addEventListener("pointerdown", () => {
  if (!window.AudioContext) return;
  ctx ??= new AudioContext();
  if (ctx.state === "suspended") ctx.resume();
});
export function toggle() {
  enabled = !enabled;
  if (enabled) play([440, 660]);
  return enabled;
}
function play(notes) {
  if (!ctx || !enabled) return;
  notes.forEach((f, i) => {
    const o = ctx.createOscillator(),
      a = ctx.createGain(),
      t = ctx.currentTime + i * 0.085;
    o.type = "triangle";
    o.frequency.setValueAtTime(f, t);
    o.frequency.exponentialRampToValueAtTime(f * 0.97, t + 0.13);
    a.gain.setValueAtTime(0.0001, t);
    a.gain.exponentialRampToValueAtTime(0.11, t + 0.006);
    a.gain.exponentialRampToValueAtTime(0.0001, t + 0.23);
    o.connect(a).connect(ctx.destination);
    o.start(t);
    o.stop(t + 0.24);
  });
}
export function cue(state, label) {
  play(
    state.result === 3
      ? [392, 330, 392]
      : state.result
        ? [523, 659, 784, 1047]
        : {
            Brilliant: [659, 988, 1318, 1568],
            Great: [587, 880],
            Blunder: [220, 147, 110],
            Miss: [330, 247],
            Mistake: [247, 196],
          }[label] || [state.turn ? 392 : 523],
  );
}
