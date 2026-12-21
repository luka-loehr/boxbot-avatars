// Renders the OG image, the README banner and the favicon from the engine itself.
//
//   node tools/art.mjs            (from repo root, with the local server on port 4747)
//
// Needs playwright-core and Google Chrome (or Chromium). Set PLAYWRIGHT to the
// directory that has node_modules/playwright-core if it is not installed here,
// and CHROME_PATH if Chrome is in a non-standard location.
import { createRequire } from 'node:module';
import { existsSync } from 'node:fs';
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

const base = process.env.BASE || 'http://127.0.0.1:4747';
const executablePath = findChrome();
const jobs = [
  { kind: 'og', width: 1200, height: 630, scale: 1, out: '../web/og.png' },
  { kind: 'og', width: 1200, height: 630, scale: 1, out: '../docs/assets/og.png' },
  { kind: 'banner', width: 1600, height: 520, scale: 2, out: '../docs/assets/banner.png' },
  { kind: 'favicon', width: 64, height: 64, scale: 2, out: '../web/favicon.png', clear: true },
];

const browser = await chromium.launch({
  ...(executablePath ? { executablePath } : {}),
  headless: true,
});
for (const job of jobs) {
  const page = await browser.newPage({
    viewport: { width: job.width, height: job.height },
    deviceScaleFactor: job.scale,
  });
  await page.goto(`${base}/tools/art.html?kind=${job.kind}`);
  await page.waitForSelector('body[data-ready]');
  const out = path.join(here, job.out);
  await page.locator('#art').screenshot({ path: out, omitBackground: !!job.clear });
  console.log(`${job.kind} -> ${path.relative(process.cwd(), out)}`);
  await page.close();
}
await browser.close();
