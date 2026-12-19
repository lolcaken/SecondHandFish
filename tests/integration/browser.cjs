const { chromium } = require("playwright"),
  assert = require("node:assert/strict"),
  { execFileSync } = require("node:child_process");
(async () => {
  const browser = await chromium.launch({
    executablePath: process.env.CHROME || "/usr/bin/chromium",
    args: ["--no-sandbox"],
  });
  try {
    const page = await browser.newPage({
      viewport: { width: 1360, height: 950 },
    });
    page.setDefaultTimeout(5000);
    page.on("pageerror", console.error);
    page.on("console", (e) => console.log(e.text()));
    await page.goto(process.env.DEMO || "http://127.0.0.1:8100");
    await page.waitForSelector('#status:text-is("Tablebase")');
    await page.waitForSelector('#review:has-text("Blunder")');
    await page.waitForTimeout(250);
    await page.screenshot({ path: "docs/demo.png" });
    const native = execFileSync("target/release/secondhandfish", {
      input: "position moves A1 B2 C3 A3\ngo\n",
    }).toString();
    assert.equal(
      await page.getAttribute(".best", "aria-label"),
      native.match(/bestmove (\w+)/)[1],
    );
    await page.click("#mistake");
    await page.waitForSelector('#count:text-is("3")');
    await page.click("#end");
    await page.waitForSelector('#count:text-is("4")');
    await page.waitForSelector(".best");
    await page.click(".best");
    await page.waitForSelector('#count:text-is("5")');
    await page.click("#undo");
    await page.waitForSelector('#count:text-is("4")');
    await page.click("#play");
    await page.click('[aria-label="A1"]');
    await page.waitForSelector('#count:text-is("2")');
    await page.click("#analysis");
    await page.selectOption("#preset", { index: 7 });
    await page.waitForSelector("#board button:nth-child(225)");
    await page.selectOption("#preset", { index: 0 });
    await page.waitForSelector('#status:text-is("Tablebase")');
    await page.click("#reset");
    await page.selectOption("#side", { index: 1 });
    await page.click("#options .primary");
    await page.waitForSelector('#count:text-is("1")');
    await page.click("#sound");
    await page.click("#analysis");
    await page.selectOption("#preset", { label: "Ultimate" });
    await page.waitForSelector("#board button:nth-child(81)");
    await page.click('[aria-label="B1"]');
    await page.waitForSelector('#count:text-is("1")');
    assert.equal(await page.locator("#board button:enabled").count(), 9);
    await page.selectOption("#preset", { index: 0 });
    await page.waitForSelector('#status:text-is("Tablebase")');
    await page.setViewportSize({ width: 375, height: 800 });
    await page.waitForTimeout(300);
    assert.equal(await page.locator("#board button").count(), 9);
    assert(
      await page.evaluate(
        () => document.documentElement.scrollWidth <= innerWidth,
      ),
    );
    console.log("Browser checks passed");
  } finally {
    await browser.close();
  }
})();
