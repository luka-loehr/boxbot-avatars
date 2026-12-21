// Drives the demo page in a real Chrome, in real time: state buttons, pointer, poke, stroke,
// a jump of the whole team, the interrupt test. Prints the states it saw and any console error.
//
//   node tools/check.mjs [out-dir]          (from repo root, with the local server on port 4747)
//   BASE=https://boxbot-avatars.lukaloehr.com/ node tools/check.mjs
//
// Needs playwright-core and Google Chrome (or Chromium). Set PLAYWRIGHT to the
// directory that has node_modules/playwright-core if it is not installed here,
// and CHROME_PATH if Chrome is in a non-standard location.
import { createRequire } from 'node:module';
import { existsSync, mkdirSync } from 'node:fs';
import { fileURLToPath } from 'node:url';
import path from 'node:path';

const here = path.dirname(fileURLToPath(import.meta.url));

function loadPlaywright() {
  const candidates = [
    process.env.PLAYWRIGHT,
    here,
    path.resolve(here, '..'),
  ].filter(Boolean);
  for (const dir of candidates) {
    try {
      const req = createRequire(path.join(dir, 'package.json'));
      return req('playwright-core');
    } catch {}
  }
  throw new Error('playwright-core not found. Set PLAYWRIGHT=/path/to/dir-with-node_modules.');
}

function findChrome() {
  const envPath = process.env.CHROME_PATH || process.env.CHROME;
  if (envPath) return envPath;
  const candidates = [
    '/Applications/Google Chrome.app/Contents/MacOS/Google Chrome',
    '/Applications/Chromium.app/Contents/MacOS/Chromium',
    '/usr/bin/google-chrome',
    '/usr/bin/google-chrome-stable',
    '/usr/bin/chromium',
    '/usr/bin/chromium-browser',
  ];
  return candidates.find((p) => existsSync(p));
}

const { chromium } = loadPlaywright();
const out = process.argv[2] || path.join(here, '..', 'shots');
mkdirSync(out, { recursive: true });
const executablePath = findChrome();
const browser = await chromium.launch({
  ...(executablePath ? { executablePath } : {}),
  headless: true,
});
const page = await browser.newPage({ viewport: { width: 1240, height: 900 }, deviceScaleFactor: 2, colorScheme: 'light' });
const errors = [];
page.on('pageerror', (e) => errors.push('pageerror: ' + e.message));
page.on('console', (m) => { if (m.type() === 'error') errors.push('console: ' + m.text()); });
const BASE = process.env.BASE || 'http://127.0.0.1:4747/web/';
await page.goto(BASE);
await page.waitForFunction(() => window.lab);
const wait = (ms) => page.waitForTimeout(ms);
const state = () => page.evaluate(() => lab.main.state);
const stage = page.locator('#stage');
const log = {};
await wait(800);
await page.getByRole('button', { name: 'working', exact: true }).click();
await wait(1500); log.working = await state();
await stage.screenshot({ path: `${out}/e2e-working.png` });
await page.getByRole('button', { name: 'asleep', exact: true }).click();
await wait(2600); log.asleep = await state();
await stage.screenshot({ path: `${out}/e2e-asleep.png` });
await page.getByRole('button', { name: 'talking', exact: true }).click();
await wait(300); log.wakingFirst = await state();
await wait(1300); log.thenTalking = await state();
await page.getByRole('button', { name: 'done', exact: true }).click();
await wait(450); await stage.screenshot({ path: `${out}/e2e-done.png` });
await wait(1600); log.afterDone = await state();
// eyes follow the pointer
await page.mouse.move(1100, 700); await wait(700);
await stage.screenshot({ path: `${out}/e2e-look.png` });
// poke: click the avatar
const box = await page.locator('#main canvas').boundingBox();
await page.mouse.click(box.x + box.width * 0.5, box.y + box.height * 0.62);
await wait(160); await stage.screenshot({ path: `${out}/e2e-poke.png` });
await wait(900);
// stroke it
for (let i = 0; i < 40; i++) { await page.mouse.move(box.x + box.width * (0.35 + 0.3 * ((i % 8) / 8)), box.y + box.height * 0.6); await wait(16); }
await wait(250); await stage.screenshot({ path: `${out}/e2e-pet.png` });
// everyone jumps: the roster at the top of the jump
await page.locator('#all').check();
await page.getByRole('button', { name: 'cheer', exact: true }).click();
await wait(330); await page.locator('#roster').screenshot({ path: `${out}/e2e-jump.png` });
await wait(1500);
await page.locator('#all').uncheck();
// interrupts
await page.getByRole('button', { name: 'Interrupt 40x' }).click();
await wait(3000); await stage.screenshot({ path: `${out}/e2e-chaos.png` });
await wait(4500); log.afterChaos = await state();
// colour and shape
await page.getByRole('button', { name: 'sky', exact: true }).click();
await page.getByRole('button', { name: 'soft', exact: true }).click();
log.color = await page.evaluate(() => lab.main.color); log.shape = await page.evaluate(() => lab.main.shape);
// frame rate over one second
log.fps = await page.evaluate(() => new Promise((res) => { let n = 0; const t0 = performance.now(); const f = (t) => { n++; t - t0 < 1000 ? requestAnimationFrame(f) : res(n); }; requestAnimationFrame(f); }));
log.bots = await page.evaluate(() => 1 + lab.others.length + lab.small.length);
log.errors = errors;
console.log(JSON.stringify(log, null, 1));
await browser.close();
