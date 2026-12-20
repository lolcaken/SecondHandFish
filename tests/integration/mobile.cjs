const { chromium } = require("playwright"),
  assert = require("node:assert/strict");
(async () => {
  const browser = await chromium.launch({
    executablePath: process.env.CHROME || "/usr/bin/chromium",
    args: ["--no-sandbox"],
  });
  try {
    const page = await browser.newPage({
      viewport: { width: 390, height: 844 },
      isMobile: true,
      hasTouch: true,
    });
    page.setDefaultTimeout(12000);
    const errors = [];
    page.on("pageerror", (e) => errors.push(e.message));
    await page.goto(process.env.DEMO || "http://127.0.0.1:8100");
    await page.waitForSelector('#status:text-is("Tablebase")');
    await page.waitForTimeout(300);
    if (!process.env.DEMO)
      await page.screenshot({ path: "docs/mobile.png", fullPage: true });
    for (const width of [320, 360, 390, 430]) {
      await page.setViewportSize({ width, height: 820 });
      await page.evaluate(
        () =>
          new Promise((resolve) =>
            requestAnimationFrame(() => requestAnimationFrame(resolve)),
          ),
      );
      assert(
        await page.evaluate(
          () =>
            document.documentElement.scrollWidth <= innerWidth &&
            innerWidth === document.documentElement.clientWidth,
        ),
      );
    }
    await page.tap("#help");
    await page.waitForSelector("#guide[open]");
    await page.tap("#guide .cancel");
    // Check scheduling directly so a slow device or a cold Wasm start
    // doesn't count as a playback delay. The offline check has a 12s timeout.
    await page.evaluate(() => {
      const original = window.setTimeout;
      const waits = [];
      window.setTimeout = (fn, ms, ...args) => {
        if (ms > 0 && ms !== 12000) waits.push(ms);
        return original(fn, ms, ...args);
      };
      window.finishTiming = () => {
        window.setTimeout = original;
        return waits;
      };
    });
    await page.tap("#play");
    await page.waitForSelector('#count:text-is("0")');
    await page.tap('[aria-label="A1"]');
    await page.waitForSelector('#count:text-is("2")');
    assert.equal(await page.locator("#board .mark").count(), 2);
    await page.tap("#undo");
    await page.waitForSelector('#count:text-is("0")');
    await page.tap("#reset");
    await page.selectOption("#mode", { index: 3 });
    await page.tap("#options .primary");
    await page.waitForSelector('#status:text-is("Local")');
    for (const [j, m] of ["A1", "B1", "A2", "C2", "A3"].entries()) {
      await page.tap('[aria-label="' + m + '"]');
      await page.waitForSelector('#count:text-is("' + (j + 1) + '")');
    }
    await page.waitForSelector('#turn:text-is("X wins")');
    assert.equal(await page.locator("#board .won").count(), 3);
    // A solved game can finish before the next touch. Pause as soon
    // as the first move lands to exercise both pause and immediate resume.
    await page.evaluate(() => {
      const counter = document.getElementById("count");
      const observer = new MutationObserver(() => {
        if (counter.textContent === "1") {
          observer.disconnect();
          document.getElementById("hold").click();
        }
      });
      observer.observe(counter, { childList: true });
    });
    await page.tap("#modes button:nth-child(3)");
    await page.waitForSelector('#status:text-is("Paused")');
    await page.waitForSelector("#board .best .rank");
    assert.equal(await page.locator("#board .rank").count(), 3);
    assert.equal(await page.locator("#guess,#step,#pace").count(), 0);
    await page.tap("#hold");
    await page.waitForSelector('#turn:text-is("Draw")');
    await page.waitForSelector('#count:text-is("9")');
    assert.deepEqual(await page.evaluate(() => window.finishTiming()), []);
    await page.tap("#replay");
    await page.waitForSelector('#count:text-is("0")');
    await page.waitForSelector('#count:text-is("1")');
    await page.tap("#end");
    await page.waitForSelector('#count:text-is("9")');
    await page.selectOption("#preset", { index: 7 });
    await page.waitForSelector("#board button:nth-child(225)");
    await page.waitForSelector("#board .rank");
    await page.setViewportSize({ width: 320, height: 810 });
    await page.tap("#modes button:nth-child(3)");
    await page.tap("#hold");
    await page.waitForSelector('#status:text-is("Paused")');
    await page.waitForSelector("#board .rank");
    assert(
      await page.evaluate(() => document.documentElement.scrollWidth <= 320),
    );
    await page.tap("#analysis");
    await page.selectOption("#preset", { label: "19 × 19" });
    await page.waitForSelector('#board button[aria-label="S19"]');
    await page.tap("#rule");
    await page.fill("#length", "4");
    await page.waitForSelector('#target-note:has-text("4 Xs or 4 Os")');
    await page.tap("#dimensions .primary");
    await page.waitForSelector('#rule:text-is("4 in a row")');
    assert.equal(await page.locator("#board button").count(), 361);
    await page.selectOption("#preset", { label: "32 × 32" });
    await page.waitForSelector('#board button[aria-label="AF32"]');
    await page.tap("#zoom");
    assert(
      await page
        .locator("#board")
        .evaluate((b) => b.getBoundingClientRect().width < innerWidth),
    );
    await page.tap("#focus");
    await page.waitForSelector("#focusmode[open] #board");
    await page.tap("#zoom");
    assert(
      await page
        .locator("#boardscroll")
        .evaluate((b) => b.scrollLeft > 0 && b.scrollTop > 0),
    );
    await page.tap("#focus");
    await page.waitForSelector("#focusmode[open]", { state: "hidden" });
    await page.selectOption("#preset", { label: "256 × 256" });
    await page.waitForSelector("#board.virtual button");
    assert((await page.locator("#board button").count()) < 1000);
    await page.fill("#square", "IV256");
    await page.tap("#navigate button");
    await page.tap('[aria-label="IV256"]');
    await page.waitForSelector('[aria-label="IV256 X"]');
    await page.tap("#zoom");
    await page.waitForSelector("#board.overview");
    assert(
      await page.evaluate(
        () =>
          document.documentElement.scrollWidth <= 320 &&
          document.getElementById("boardscroll").clientHeight < 400,
      ),
    );
    await page.tap("#board.overview");
    await page.tap("#locate");
    await page.waitForSelector('[aria-label="IV256 X"]');
    await page.tap("#rule");
    await page.fill("#length", "256");
    await page.tap("#dimensions .primary");
    await page.waitForSelector('#rule:text-is("256 in a row")');
    await page.tap("#theme");
    assert(await page.locator("body.light").count());
    await page.tap("#theme");
    await page.selectOption("#preset", { label: "Custom…" });
    await page.fill("#width", "32");
    await page.fill("#height", "24");
    await page.fill("#length", "20");
    await page.tap("#dimensions .primary");
    await page.waitForSelector('#board button[aria-label="AF24"]');
    await page.tap("#settings");
    await page.fill("#ms", "1");
    assert(
      await page.locator("#ms").evaluate((input) => input.checkValidity()),
    );
    await page.fill("#ms", "120000");
    assert(
      await page.locator("#ms").evaluate((input) => input.checkValidity()),
    );
    await page.fill("#ms", "0");
    await page.tap("#options .primary");
    await page.waitForSelector('#status:text-is("Complete")');
    await page.tap("#settings");
    await page.check("#unlimited");
    assert(await page.locator("#ms").isDisabled());
    await page.tap("#options .primary");
    await page.tap("#pause");
    await page.waitForSelector('#status:text-is("Paused")');
    assert(
      await page.evaluate(() => document.documentElement.scrollWidth <= 320),
    );
    await page.tap("#reset");
    await page.selectOption("#mode", { index: 1 });
    await page.tap("#challengeStart");
    await page.waitForSelector('#count:text-is("1")');
    await page.waitForSelector('#board [aria-label="J10 X"]');
    await page.waitForSelector('#review:has-text("Best"):has-text("Exact")');
    await page.tap('[aria-label="K11"]');
    await page.waitForSelector('#count:text-is("3")');
    assert.equal(await page.locator("#board .cross").count(), 2);
    const link = new URL(page.url());
    link.searchParams.set("challenge", "32");
    await page.goto(link.href);
    await page.waitForSelector('#board [aria-label="Q17 X"]');
    await page.waitForSelector('#rule:text-is("4 in a row")');
    assert(
      await page.locator('#board [aria-label="Q17 X"]').evaluate((el) => {
        const box = el.getBoundingClientRect();
        return box.left > 0 && box.right < innerWidth;
      }),
    );
    for (let ply = 1; ply <= 11; ply += 2) {
      await page.waitForSelector('#count:text-is("' + ply + '")');
      if ((await page.locator("#turn").textContent()) === "X wins") break;
      assert(ply < 11, "X must win by its sixth move");
      await page.locator("#board button:enabled").first().tap();
    }
    await page.waitForSelector('#turn:text-is("X wins")');
    assert((await page.locator("#board .won").count()) >= 4);
    assert.deepEqual(errors, []);
    console.log("Touch checks passed", page.url());
    if (!process.env.DEMO) {
      await page.context().close();
      await require("./offline.cjs")(browser, "http://127.0.0.1:8100/");
    }
  } finally {
    await browser.close();
  }
})();
