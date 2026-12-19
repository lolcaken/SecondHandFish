const assert = require("node:assert/strict");

// Test a fresh installation, then close the last tab, drop networking and
// relaunch. The engine worker and its Wasm binary must work from storage.
async function offline(browser, url) {
  const context = await browser.newContext({
    viewport: { width: 390, height: 844 },
    isMobile: true,
    hasTouch: true,
  });
  const errors = [];
  context.on("page", (page) =>
    page.on("pageerror", (e) => errors.push(e.message)),
  );
  try {
    const first = await context.newPage();
    await first.goto(url);
    await first.tap("#help");
    await first.waitForSelector('#availability:text-is("Ready offline")');
    await first.close();
    await context.setOffline(true);
    const game = await context.newPage();
    const home = new URL("./", url).href;
    await game.goto(home);
    assert.equal(await game.evaluate(() => navigator.onLine), false);
    await game.waitForSelector('#status:text-is("Tablebase")');
    await game.tap("#play");
    await game.waitForSelector('#count:text-is("0")');
    await game.tap('[aria-label="A1"]');
    await game.waitForSelector('#count:text-is("2")');
    assert.equal(await game.locator("#board .mark").count(), 2);
    await game.goto(home + "?challenge=19");
    await game.waitForSelector('#board [aria-label="J10 X"]');
    await game.tap('[aria-label="K11"]');
    await game.waitForSelector('#count:text-is("3")');
    await game.reload();
    await game.waitForSelector('#board [aria-label="J10 X"]');
    await game.tap("#help");
    await game.waitForSelector('#availability:text-is("Ready offline")');
    assert.deepEqual(errors, []);
    console.log(
      "Offline restart, engine replies and challenge reload passed",
      home,
    );
  } finally {
    await context.close();
  }
}

module.exports = offline;
if (require.main === module) {
  (async () => {
    const { chromium } = require("playwright");
    const browser = await chromium.launch({
      executablePath: process.env.CHROME || "/usr/bin/chromium",
      args: ["--no-sandbox"],
    });
    try {
      await offline(browser, process.env.DEMO || "http://127.0.0.1:8100/");
    } finally {
      await browser.close();
    }
  })();
}
