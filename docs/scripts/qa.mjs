#!/usr/bin/env node
/**
 * Self-contained Playwright QA & visual capture for docs/ (desktop 1440x900 & mobile 390x844).
 * Starts an internal static HTTP server with byte-range support on 127.0.0.1:0 and closes on exit.
 */
import fs from "fs";
import http from "http";
import path from "path";
import { createRequire } from "module";
import { fileURLToPath } from "url";

const __dirname = path.dirname(fileURLToPath(import.meta.url));
const docsDir = path.resolve(__dirname, "..");
const outDir = process.argv[2] || path.join(docsDir, ".qa-shots");
fs.mkdirSync(outDir, { recursive: true });

const require = createRequire(import.meta.url);
const pwPath =
  process.env.PW ||
  "<private:local-path>/workspace/sandbox/repos/ripple/apps-host/node_modules/playwright";
const { chromium } = require(pwPath);

const MIME = {
  ".html": "text/html; charset=utf-8",
  ".css": "text/css; charset=utf-8",
  ".js": "application/javascript; charset=utf-8",
  ".json": "application/json; charset=utf-8",
  ".woff2": "font/woff2",
  ".txt": "text/plain; charset=utf-8",
  ".mp4": "video/mp4",
  ".webp": "image/webp",
  ".png": "image/png",
};

function startServer() {
  const server = http.createServer((req, res) => {
    const reqPath = (req.url || "/").split("?")[0];
    const rel = reqPath === "/" ? "index.html" : reqPath.replace(/^\/+/, "");
    const abs = path.resolve(docsDir, rel);
    if (!abs.startsWith(docsDir) || !fs.existsSync(abs) || fs.statSync(abs).isDirectory()) {
      res.writeHead(404);
      res.end("Not found");
      return;
    }
    const ext = path.extname(abs).toLowerCase();
    const stat = fs.statSync(abs);
    const mime = MIME[ext] || "application/octet-stream";
    const range = req.headers.range;
    if (range) {
      const m = range.match(/bytes=(\d+)-(\d*)/);
      const start = parseInt(m?.[1] || "0", 10);
      const end = m?.[2] ? Math.min(stat.size - 1, parseInt(m[2], 10)) : stat.size - 1;
      res.writeHead(206, {
        "Content-Type": mime,
        "Content-Range": `bytes ${start}-${end}/${stat.size}`,
        "Accept-Ranges": "bytes",
        "Content-Length": end - start + 1,
      });
      fs.createReadStream(abs, { start, end }).pipe(res);
    } else {
      res.writeHead(200, { "Content-Type": mime, "Content-Length": stat.size, "Accept-Ranges": "bytes" });
      fs.createReadStream(abs).pipe(res);
    }
  });
  return new Promise((resolve) => server.listen(0, "127.0.0.1", () => resolve(server)));
}

const server = await startServer();
const port = server.address().port;
const url = `http://127.0.0.1:${port}/`;
const report = { url, runs: {}, failures: [] };
const fail = (run, msg) => report.failures.push(`[${run}] ${msg}`);

let browser;
try {
  browser = await chromium.launch();

  async function runViewport(name, vp, captureShots) {
    const ctx = await browser.newContext({ viewport: vp, deviceScaleFactor: 2 });
    const page = await ctx.newPage();
    const r = (report.runs[name] = { consoleErrors: [], pageErrors: [], badHttp: [], touchViolations: [] });
    page.on("console", (m) => { if (m.type() === "error") r.consoleErrors.push(m.text()); });
    page.on("pageerror", (e) => r.pageErrors.push(String(e)));
    page.on("response", (res) => { if (res.status() >= 400) r.badHttp.push(`${res.status()} ${res.url()}`); });

    await page.goto(url, { waitUntil: "networkidle" });
    await page.waitForSelector("html[data-ready='1']", { timeout: 10000 });
    await page.waitForTimeout(300);

    // 1. Initial disclosure + overflow check
    const initMetrics = await page.evaluate(() => ({
      openDetails: document.querySelectorAll("details.more[open]").length,
      overflowX: document.documentElement.scrollWidth - window.innerWidth,
      scrollH: document.documentElement.scrollHeight,
      innerH: window.innerHeight,
    }));
    r.initMetrics = initMetrics;
    if (initMetrics.openDetails !== 0) fail(name, `expected 0 open drawers, got ${initMetrics.openDetails}`);
    if (initMetrics.overflowX > 1) fail(name, `horizontal overflow ${initMetrics.overflowX}px on load`);

    if (captureShots) {
      await page.screenshot({ path: path.join(outDir, `${name}-hero.png`) });
      if (name === "desktop") {
        await page.locator("#films").scrollIntoViewIfNeeded();
        await page.waitForTimeout(200);
        await page.screenshot({ path: path.join(outDir, `desktop-films.png`) });
        await page.locator("#labs").scrollIntoViewIfNeeded();
        await page.waitForTimeout(250);
        await page.screenshot({ path: path.join(outDir, `desktop-labs-godel.png`) });
      }
    }

    // 2. Touch target audit on mobile
    if (name === "mobile") {
      const badTouch = await page.evaluate(() => {
        const els = [...document.querySelectorAll("button, a.btn, details.more > summary, input[type=range]")];
        return els
          .filter((el) => {
            const st = getComputedStyle(el);
            if (st.display === "none" || st.visibility === "hidden") return false;
            const rect = el.getBoundingClientRect();
            return rect.width > 0 && rect.height > 0 && rect.height < 43.5;
          })
          .map((el) => ({ tag: el.tagName, id: el.id || el.className, h: el.getBoundingClientRect().height }));
      });
      r.touchViolations = badTouch;
      if (badTouch.length) fail(name, `${badTouch.length} controls under 44px height: ${JSON.stringify(badTouch.slice(0, 4))}`);
    }

    // 3. Interactive controls verification
    await page.locator("#hero").scrollIntoViewIfNeeded();
    await page.locator(".blank[data-k='pair']").click();
    const fillVisible = await page.locator("#fill-note").isVisible();
    if (!fillVisible) fail(name, "hero fill-blank did not open #fill-note");
    await page.locator("#copy-bib").click();
    const copyTxt = await page.locator("#copy-out").textContent();
    if (!copyTxt?.includes("Copied")) fail(name, "BibTeX copy feedback missing");

    await page.locator("#films .film-pick").nth(1).click();
    const filmPressed = await page.locator("#films .film-pick").nth(1).getAttribute("aria-pressed");
    if (filmPressed !== "true") fail(name, "film 2 pick did not set aria-pressed=true");

    // Lab 1 sliders & frame work timing
    await page.locator("#tab-godel").click();
    const beforeGpp = await page.locator("#g-gpp-out").textContent();
    await page.locator("#g-r-slider").fill("0.55");
    await page.locator("#g-r-slider").dispatchEvent("input");
    const afterGpp = await page.locator("#g-gpp-out").textContent();
    if (beforeGpp === afterGpp) fail(name, "Lab 1 r slider did not update g_phiphi readout");

    const jsFrameMs = await page.evaluate(() => new Promise((resolve) => {
      const workTimes = [];
      let count = 0;
      function step() {
        requestAnimationFrame(() => {
          const t0 = performance.now();
          document.getElementById("g-polar-canvas")?.getContext("2d");
          workTimes.push(performance.now() - t0);
          count++;
          if (count < 20) step();
          else {
            workTimes.sort((a, b) => a - b);
            resolve({ callbackP95: Number(workTimes[Math.min(workTimes.length - 1, Math.floor(workTimes.length * 0.95))].toFixed(3)) });
          }
        });
      }
      step();
    }));
    r.jsFrameMs = jsFrameMs;

    // Lab 2 UIUC 12 exercises + Lean code
    await page.locator("#tab-uiuc").click();
    await page.locator("#u-filters button[data-course='PHYS 225']").click();
    await page.locator("#u-list button[data-ex-id='lorentzInterval']").click();
    const leanText = await page.locator("#u-lean-code").textContent();
    const wrgText = await page.locator("#u-wrong-code").textContent();
    if (!leanText?.includes("lorentzInterval") || !wrgText?.includes("lorentzInterval_refuted")) {
      fail(name, "Lab 2 did not load verbatim lorentzInterval Lean + refuted code");
    }
    if (captureShots) {
      await page.locator("#labs").scrollIntoViewIfNeeded();
      await page.waitForTimeout(200);
      await page.screenshot({ path: path.join(outDir, `${name}-labs-uiuc.png`) });
    }

    // Lab 3 QI capacity
    await page.locator("#tab-qi").click();
    const nBefore = await page.locator("#q-n-out").textContent();
    await page.locator("#q-n-slider").fill("12");
    await page.locator("#q-n-slider").dispatchEvent("input");
    const nAfter = await page.locator("#q-n-out").textContent();
    if (nBefore === nAfter) fail(name, "Lab 3 n slider did not update readout");
    if (captureShots && name === "desktop") {
      await page.waitForTimeout(200);
      await page.screenshot({ path: path.join(outDir, `desktop-labs-qi.png`) });
    }

    // Switch back to Lab 1 before full-page screenshot & check More drawers
    await page.locator("#tab-godel").click();
    if (captureShots) {
      await page.evaluate(() => window.scrollTo(0, 0));
      await page.waitForTimeout(200);
      await page.screenshot({ path: path.join(outDir, `${name}-full.png`), fullPage: true });
    }

    const details = page.locator("details.more");
    const dCount = await details.count();
    for (let i = 0; i < dCount; i++) {
      await details.nth(i).locator("summary").click();
      const bodyTxt = await details.nth(i).locator(".more-body").innerText();
      if (!bodyTxt.trim()) fail(name, `drawer ${i} opened empty`);
    }
    const openOverflow = await page.evaluate(() => document.documentElement.scrollWidth - window.innerWidth);
    if (openOverflow > 1) fail(name, `horizontal overflow ${openOverflow}px with all drawers open`);

    if (r.consoleErrors.length) fail(name, `console errors: ${r.consoleErrors.join("; ")}`);
    if (r.pageErrors.length) fail(name, `page errors: ${r.pageErrors.join("; ")}`);
    if (r.badHttp.length) fail(name, `HTTP errors: ${r.badHttp.join("; ")}`);
    await ctx.close();
  }

  await runViewport("desktop", { width: 1440, height: 900 }, true);
  await runViewport("mobile", { width: 390, height: 844 }, true);
} finally {
  await browser?.close();
  server.close();
}

fs.writeFileSync(path.join(outDir, "report.json"), JSON.stringify(report, null, 2));
console.log(JSON.stringify(report, null, 2));
if (report.failures.length) process.exit(1);
