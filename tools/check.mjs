// Drives the demo page in a real headless Chrome: state buttons, pointer, poke, stroke,
// a jump of the whole team, and the 40x interrupt stress test.
//
// Zero-setup & 15x+ faster agent mode:
//   node tools/check.mjs --fast [--no-shots] [out-dir]
//
// Real-time mode (original 21.5s wall-clock choreography waits):
//   node tools/check.mjs [out-dir]
//   BASE=https://boxbot-avatars.lukaloehr.com/ node tools/check.mjs --fast
//
// Uses playwright-core when installed, or falls back automatically to zero-dependency
// Chrome DevTools Protocol (Node >= 22 built-in WebSocket). If BASE is unset and port
// 4747 is not listening, starts an ephemeral in-process static server automatically.
import { spawn } from 'node:child_process';
import { existsSync, mkdirSync, mkdtempSync, readFileSync, rmSync, statSync, writeFileSync } from 'node:fs';
import { createServer } from 'node:http';
import { createRequire } from 'node:module';
import net from 'node:net';
import os from 'node:os';
import path from 'node:path';
import { fileURLToPath } from 'node:url';

const here = path.dirname(fileURLToPath(import.meta.url));
const root = path.resolve(here, '..');

const rawArgs = process.argv.slice(2);
const FAST = process.env.BOXBOT_FAST === '1' || rawArgs.includes('--fast');
const NO_SHOTS = rawArgs.includes('--no-shots');
const posArgs = rawArgs.filter((a) => !a.startsWith('--'));
const out = posArgs[0] || path.join(root, 'shots');
if (!NO_SHOTS) mkdirSync(out, { recursive: true });

function tryLoadPlaywright() {
  const candidates = [process.env.PLAYWRIGHT, here, root].filter(Boolean);
  for (const dir of candidates) {
    try {
      const req = createRequire(path.join(dir, 'package.json'));
      return req('playwright-core');
    } catch {}
  }
  return null;
}

function findChrome() {
  const envPath = process.env.CHROME_PATH || process.env.CHROME;
  if (envPath && existsSync(envPath)) return envPath;
  const candidates = [
    '/opt/kiste/bin/google-chrome',
    '/Applications/Google Chrome.app/Contents/MacOS/Google Chrome',
    '/Applications/Chromium.app/Contents/MacOS/Chromium',
    '/usr/bin/google-chrome',
    '/usr/bin/google-chrome-stable',
    '/usr/bin/chromium',
    '/usr/bin/chromium-browser',
  ];
  return candidates.find((p) => existsSync(p));
}

const MIME = {
  '.html': 'text/html; charset=utf-8',
  '.js': 'text/javascript; charset=utf-8',
  '.mjs': 'text/javascript; charset=utf-8',
  '.css': 'text/css; charset=utf-8',
  '.wasm': 'application/wasm',
  '.png': 'image/png',
  '.svg': 'image/svg+xml',
  '.woff2': 'font/woff2',
  '.json': 'application/json; charset=utf-8',
};

function isPortOpen(port) {
  return new Promise((resolve) => {
    const sock = net.connect({ host: '127.0.0.1', port });
    sock.once('connect', () => { sock.destroy(); resolve(true); });
    sock.once('error', () => { sock.destroy(); resolve(false); });
  });
}

async function ensureServer() {
  if (process.env.BASE) return { base: process.env.BASE, close: async () => {} };
  if (await isPortOpen(4747)) return { base: 'http://127.0.0.1:4747/web/', close: async () => {} };

  const srv = createServer((req, res) => {
    const urlPath = decodeURIComponent((req.url || '/').split('?')[0]);
    let rel = urlPath.replace(/^\/+/, '');
    let abs = path.resolve(root, rel);
    if (!abs.startsWith(root)) {
      res.writeHead(403).end('Forbidden');
      return;
    }
    try {
      if (existsSync(abs) && statSync(abs).isDirectory()) abs = path.join(abs, 'index.html');
      if (!existsSync(abs)) {
        res.writeHead(404).end('Not found');
        return;
      }
      const ext = path.extname(abs).toLowerCase();
      res.writeHead(200, { 'content-type': MIME[ext] || 'application/octet-stream' });
      res.end(readFileSync(abs));
    } catch {
      res.writeHead(500).end('Internal error');
    }
  });

  await new Promise((res) => srv.listen(0, '127.0.0.1', res));
  const { port } = srv.address();
  return {
    base: `http://127.0.0.1:${port}/web/`,
    close: () => new Promise((res) => srv.close(() => res())),
  };
}

class MiniCDPDriver {
  constructor(executablePath, isExternal) {
    this.executablePath = executablePath;
    this.isExternal = isExternal;
    this.userDataDir = mkdtempSync(path.join(os.tmpdir(), 'boxbot-cdp-'));
    this.proc = null;
    this.ws = null;
    this.seq = 0;
    this.pending = new Map();
    this.errors = [];
  }

  async launch() {
    const freePort = await new Promise((res) => {
      const s = net.createServer();
      s.listen(0, '127.0.0.1', () => { const p = s.address().port; s.close(() => res(p)); });
    });
    const args = [
      '--headless=new',
      '--no-sandbox',
      '--disable-gpu',
      '--disable-dev-shm-usage',
      '--no-first-run',
      '--no-default-browser-check',
      `--user-data-dir=${this.userDataDir}`,
      `--remote-debugging-port=${freePort}`,
      'about:blank',
    ];
    const proxy = process.env.HTTPS_PROXY || process.env.https_proxy || process.env.HTTP_PROXY || process.env.http_proxy;
    if (this.isExternal && proxy) {
      args.splice(args.length - 1, 0, `--proxy-server=${proxy}`, '--proxy-bypass-list=127.0.0.1;localhost');
    }
    this.proc = spawn(this.executablePath, args, {
      stdio: ['ignore', 'ignore', 'pipe'],
      env: { ...process.env, NO_PROXY: '127.0.0.1,localhost', no_proxy: '127.0.0.1,localhost' },
    });

    let list = null;
    for (let i = 0; i < 60; i++) {
      try {
        const r = await fetch(`http://127.0.0.1:${freePort}/json/list`);
        if (r.ok) {
          const tabs = await r.json();
          const page = tabs.find((t) => t.type === 'page');
          if (page?.webSocketDebuggerUrl) { list = page; break; }
        }
      } catch {}
      await new Promise((r) => setTimeout(r, 40));
    }
    if (!list) throw new Error('Timed out waiting for headless Chrome CDP endpoint');

    this.ws = new WebSocket(list.webSocketDebuggerUrl);
    await new Promise((res, rej) => {
      this.ws.onopen = () => res();
      this.ws.onerror = (e) => rej(e);
    });
    this.ws.onmessage = (ev) => {
      const msg = JSON.parse(ev.data);
      if (msg.id && this.pending.has(msg.id)) {
        const { resolve, reject } = this.pending.get(msg.id);
        this.pending.delete(msg.id);
        if (msg.error) reject(new Error(msg.error.message));
        else resolve(msg.result);
      } else if (msg.method === 'Runtime.exceptionThrown') {
        const d = msg.params?.exceptionDetails;
        this.errors.push('pageerror: ' + (d?.exception?.description || d?.text || 'unknown'));
      } else if (msg.method === 'Runtime.consoleAPICalled' && msg.params?.type === 'error') {
        const txt = (msg.params.args || []).map((a) => a.value ?? a.description ?? '').join(' ');
        this.errors.push('console: ' + txt);
      }
    };

    await this.send('Page.enable');
    await this.send('Runtime.enable');
    await this.send('Emulation.setDeviceMetricsOverride', {
      width: 1240,
      height: 900,
      deviceScaleFactor: 2,
      mobile: false,
    });
    await this.send('Emulation.setEmulatedMedia', {
      features: [{ name: 'prefers-color-scheme', value: 'light' }],
    });
  }

  send(method, params = {}) {
    const id = ++this.seq;
    return new Promise((resolve, reject) => {
      this.pending.set(id, { resolve, reject });
      this.ws.send(JSON.stringify({ id, method, params }));
    });
  }

  async evaluate(fnOrExpr, arg) {
    const expression = typeof fnOrExpr === 'function'
      ? `(${fnOrExpr.toString()})(${arg === undefined ? '' : JSON.stringify(arg)})`
      : fnOrExpr;
    const res = await this.send('Runtime.evaluate', { expression, awaitPromise: true, returnByValue: true });
    if (res.exceptionDetails) {
      throw new Error(res.exceptionDetails.exception?.description || res.exceptionDetails.text);
    }
    return res.result?.value;
  }

  async goto(url) {
    await this.send('Page.navigate', { url });
    for (let i = 0; i < 200; i++) {
      const ok = await this.evaluate('Boolean(window.lab && document.readyState === "complete")').catch(() => false);
      if (ok) return;
      await new Promise((r) => setTimeout(r, 25));
    }
    throw new Error(`Timed out waiting for window.lab at ${url}`);
  }

  async clickButton(name, exact = true) {
    const found = await this.evaluate(({ label, isExact }) => {
      const accName = (el) => {
        const aria = el.getAttribute('aria-label');
        if (aria) return aria.trim();
        let out = '';
        const walk = (n) => {
          if (n.nodeType === 3) out += n.nodeValue;
          else if (n.nodeType === 1 && n.getAttribute('aria-hidden') !== 'true') {
            for (const c of n.childNodes) walk(c);
          }
        };
        walk(el);
        return out.replace(/\s+/g, ' ').trim();
      };
      const btns = [...document.querySelectorAll('button')];
      const match = btns.find((b) => {
        const text = accName(b);
        return isExact ? text === label : text.includes(label);
      });
      if (!match) return false;
      match.click();
      return true;
    }, { label: name, isExact: exact });
    if (!found) throw new Error(`Button "${name}" not found`);
  }

  async setCheckbox(selector, checked) {
    await this.evaluate(({ sel, val }) => {
      const el = document.querySelector(sel);
      if (!el) throw new Error(`Checkbox ${sel} not found`);
      if (el.checked !== val) el.click();
    }, { sel: selector, val: checked });
  }

  async boundingBox(selector) {
    return this.evaluate((sel) => {
      const el = document.querySelector(sel);
      if (!el) return null;
      const r = el.getBoundingClientRect();
      return { x: r.x + window.scrollX, y: r.y + window.scrollY, width: r.width, height: r.height };
    }, selector);
  }

  async mouseMove(x, y) {
    await this.send('Input.dispatchMouseEvent', { type: 'mouseMoved', x, y, buttons: 0 });
  }

  async mouseClick(x, y) {
    await this.send('Input.dispatchMouseEvent', { type: 'mouseMoved', x, y, buttons: 0 });
    await this.send('Input.dispatchMouseEvent', { type: 'mousePressed', x, y, button: 'left', buttons: 1, clickCount: 1 });
    await this.send('Input.dispatchMouseEvent', { type: 'mouseReleased', x, y, button: 'left', buttons: 0, clickCount: 1 });
  }

  async screenshotSelector(selector, filePath) {
    if (NO_SHOTS) return;
    const clip = await this.boundingBox(selector);
    if (!clip || clip.width <= 0 || clip.height <= 0) return;
    const { data } = await this.send('Page.captureScreenshot', {
      format: 'png',
      clip: { x: Math.max(0, clip.x), y: Math.max(0, clip.y), width: clip.width, height: clip.height, scale: 1 },
      captureBeyondViewport: true,
    });
    writeFileSync(filePath, Buffer.from(data, 'base64'));
  }

  async close() {
    try { this.ws?.close(); } catch {}
    if (this.proc) {
      try { this.proc.kill('SIGKILL'); } catch {}
    }
    try { rmSync(this.userDataDir, { recursive: true, force: true }); } catch {}
  }
}

const server = await ensureServer();
const BASE = server.base;
const isExternal = /^https?:\/\//.test(BASE) && !BASE.includes('127.0.0.1') && !BASE.includes('localhost');
const executablePath = findChrome();
const pw = tryLoadPlaywright();

let driver;
if (pw) {
  const proxy = process.env.HTTPS_PROXY || process.env.https_proxy;
  const browser = await pw.chromium.launch({
    ...(executablePath ? { executablePath } : {}),
    ...(isExternal && proxy ? { proxy: { server: proxy } } : {}),
    headless: true,
  });
  const page = await browser.newPage({ viewport: { width: 1240, height: 900 }, deviceScaleFactor: 2, colorScheme: 'light' });
  const errors = [];
  page.on('pageerror', (e) => errors.push('pageerror: ' + e.message));
  page.on('console', (m) => { if (m.type() === 'error') errors.push('console: ' + m.text()); });
  driver = {
    errors,
    goto: async (u) => { await page.goto(u); await page.waitForFunction(() => window.lab); },
    evaluate: (fn, arg) => page.evaluate(fn, arg),
    clickButton: (name, exact = true) => page.getByRole('button', { name, exact }).click(),
    setCheckbox: (sel, val) => (val ? page.locator(sel).check() : page.locator(sel).uncheck()),
    boundingBox: (sel) => page.locator(sel).boundingBox(),
    mouseMove: (x, y) => page.mouse.move(x, y),
    mouseClick: (x, y) => page.mouse.click(x, y),
    screenshotSelector: (sel, fp) => (NO_SHOTS ? Promise.resolve() : page.locator(sel).screenshot({ path: fp })),
    close: () => browser.close(),
  };
} else {
  if (!executablePath) throw new Error('Chrome/Chromium executable not found. Set CHROME_PATH.');
  const cdp = new MiniCDPDriver(executablePath, isExternal);
  await cdp.launch();
  driver = cdp;
}

try {
  await driver.goto(BASE);
  const advance = async (ms) => {
    if (FAST) {
      await driver.evaluate((sec) => {
        for (const b of [window.lab.main, ...window.lab.others, ...window.lab.small]) b.warp(sec);
      }, ms / 1000);
    } else {
      await new Promise((r) => setTimeout(r, ms));
    }
  };
  const state = () => driver.evaluate(() => window.lab.main.state);
  const log = { mode: FAST ? 'fast-warp' : 'realtime' };

  await advance(800);
  await driver.clickButton('working', true);
  await advance(1500);
  log.working = await state();
  await driver.screenshotSelector('#stage', `${out}/e2e-working.png`);

  await driver.clickButton('asleep', true);
  await advance(2600);
  log.asleep = await state();
  await driver.screenshotSelector('#stage', `${out}/e2e-asleep.png`);

  await driver.clickButton('talking', true);
  await advance(300);
  log.wakingFirst = await state();
  await advance(1300);
  log.thenTalking = await state();

  await driver.clickButton('done', true);
  await advance(450);
  await driver.screenshotSelector('#stage', `${out}/e2e-done.png`);
  await advance(1600);
  log.afterDone = await state();

  // eyes follow the pointer
  await driver.mouseMove(1100, 700);
  await advance(700);
  await driver.screenshotSelector('#stage', `${out}/e2e-look.png`);

  // poke: click the avatar
  const box = await driver.boundingBox('#main canvas');
  await driver.mouseClick(box.x + box.width * 0.5, box.y + box.height * 0.62);
  await advance(160);
  await driver.screenshotSelector('#stage', `${out}/e2e-poke.png`);
  await advance(900);

  // stroke it
  if (FAST) {
    await driver.evaluate(({ bx, by, bw, bh }) => {
      const c = document.querySelector('#main canvas');
      for (let i = 0; i < 40; i++) {
        const x = bx + bw * (0.35 + 0.3 * ((i % 8) / 8));
        c.dispatchEvent(new PointerEvent('pointermove', { bubbles: true, clientX: x, clientY: by + bh * 0.6, movementX: 12, movementY: 0 }));
      }
      window.lab.main.warp(0.25);
    }, { bx: box.x, by: box.y, bw: box.width, bh: box.height });
  } else {
    for (let i = 0; i < 40; i++) {
      await driver.mouseMove(box.x + box.width * (0.35 + 0.3 * ((i % 8) / 8)), box.y + box.height * 0.6);
      await new Promise((r) => setTimeout(r, 16));
    }
    await advance(250);
  }
  await driver.screenshotSelector('#stage', `${out}/e2e-pet.png`);

  // everyone jumps: the roster at the top of the jump
  await driver.setCheckbox('#all', true);
  await driver.clickButton('cheer', true);
  await advance(330);
  await driver.screenshotSelector('#roster', `${out}/e2e-jump.png`);
  await advance(1500);
  await driver.setCheckbox('#all', false);

  // interrupts
  if (FAST) {
    await driver.evaluate(() => {
      const names = window.lab.BoxBot.STATES.filter((s) => s !== 'waking');
      const gestures = window.lab.BoxBot.GESTURES;
      for (let i = 0; i < 40; i++) {
        window.lab.main.setState(names[(i * 7 + 3) % names.length]);
        if (i % 5 === 0) window.lab.main.play(gestures[i % gestures.length]);
        window.lab.main.warp(0.15);
      }
    });
    await driver.screenshotSelector('#stage', `${out}/e2e-chaos.png`);
    await driver.evaluate(() => {
      window.lab.main.setState('idle');
      window.lab.main.warp(1.5);
    });
    log.afterChaos = await state();
  } else {
    await driver.clickButton('Interrupt 40x', false);
    await advance(3000);
    await driver.screenshotSelector('#stage', `${out}/e2e-chaos.png`);
    await advance(4500);
    log.afterChaos = await state();
  }

  // colour and shape
  await driver.clickButton('sky', true);
  await driver.clickButton('soft', true);
  log.color = await driver.evaluate(() => window.lab.main.color);
  log.shape = await driver.evaluate(() => window.lab.main.shape);

  // frame rate sample
  const windowMs = FAST ? 200 : 1000;
  log.fps = await driver.evaluate((dur) => new Promise((res) => {
    let n = 0;
    const t0 = performance.now();
    const f = (t) => {
      n++;
      t - t0 < dur ? requestAnimationFrame(f) : res(Math.round((n * 1000) / Math.max(1, t - t0)));
    };
    requestAnimationFrame(f);
  }), windowMs);
  log.bots = await driver.evaluate(() => 1 + window.lab.others.length + window.lab.small.length);
  log.errors = driver.errors;
  console.log(JSON.stringify(log, null, 1));
  if (driver.errors.length > 0) process.exitCode = 1;
} finally {
  await driver.close();
  await server.close();
}
