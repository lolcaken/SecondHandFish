// SecondHandFish • Three squares ahead.
// This file contains the complete game and Rust engine.
// The widget launches this script in Scriptable. No server is required.
if (config.runsInWidget) {
  const tile = new ListWidget()
  tile.backgroundImage = Image.fromData(Data.fromBase64String(iconBytes()))
  tile.url = URLScheme.forRunningScript()
  Script.setWidget(tile)
} else {
  const game = new WebView()
  await game.loadHTML(gameHTML())
  await game.present(true)
}
Script.complete()

function iconBytes() {
  return ICON_BYTES
}

function gameHTML() {
  return GAME_HTML
}
