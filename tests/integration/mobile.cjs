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
      await page.evaluate(() => new Promise(resolve => requestAnimationFrame(() => requestAnimationFrame(resolve))));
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
    await page.tap("#modes button:nth-child(3)");
    await page.waitForSelector('#count:text-is("1")');
    await page.tap("#pause");
    await page.waitForSelector('#status:text-is("Paused")');
    assert.deepEqual(errors, []);
    console.log("Touch checks passed", page.url());
  } finally {
    await browser.close();
  }
})();
