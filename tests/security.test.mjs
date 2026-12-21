import assert from 'node:assert/strict';
import { execFileSync } from 'node:child_process';
import { existsSync, readFileSync } from 'node:fs';
import { dirname, join } from 'node:path';
import { test } from 'node:test';
import { fileURLToPath } from 'node:url';

const root = join(dirname(fileURLToPath(import.meta.url)), '..');

test('web JS files parse cleanly with node --check', () => {
  for (const rel of ['web/boxbot.js', 'web/app.js']) {
    execFileSync(process.execPath, ['--check', join(root, rel)]);
  }
});

test('required public web assets exist and boxbot.wasm is a valid WebAssembly module', () => {
  for (const rel of [
    'web/index.html',
    'web/404.html',
    'web/_headers',
    'web/app.css',
    'web/app.js',
    'web/boxbot.js',
    'web/boxbot.wasm',
    'web/favicon.png',
    'web/og.png',
  ]) {
    assert.equal(existsSync(join(root, rel)), true, `Missing required web asset: ${rel}`);
  }
  const wasm = readFileSync(join(root, 'web', 'boxbot.wasm'));
  assert.deepEqual([...wasm.subarray(0, 4)], [0x00, 0x61, 0x73, 0x6d], 'web/boxbot.wasm missing \\0asm header');
});

test('web/_headers sets strict CSP, frame, referrer, permissions, isolation, and HSTS headers', () => {
  const headers = readFileSync(join(root, 'web', '_headers'), 'utf8');
  assert.match(headers, /Content-Security-Policy:\s*default-src 'none'; script-src 'self' 'wasm-unsafe-eval'/);
  assert.match(headers, /base-uri 'none'/);
  assert.match(headers, /form-action 'none'/);
  assert.match(headers, /frame-ancestors 'none'/);
  assert.match(headers, /X-Content-Type-Options:\s*nosniff/);
  assert.match(headers, /X-Frame-Options:\s*DENY/);
  assert.match(headers, /Referrer-Policy:\s*strict-origin-when-cross-origin/);
  assert.match(headers, /Permissions-Policy:\s*camera=\(\)/);
  assert.match(headers, /Cross-Origin-Opener-Policy:\s*same-origin/);
  assert.match(headers, /Cross-Origin-Resource-Policy:\s*same-origin/);
  assert.match(headers, /Strict-Transport-Security:\s*max-age=31536000; includeSubDomains/);
});

test('app.js has no selector interpolation from query params and validates query inputs', () => {
  const appJs = readFileSync(join(root, 'web', 'app.js'), 'utf8');
  assert.equal(appJs.includes('querySelector(`[data-back='), false, 'Unsafe selector interpolation still present');
  assert.match(appJs, /validStyleKeys\.has\(k\)/);
  assert.match(appJs, /BoxBot\.SHAPES\.includes\(rawShape\)/);
  assert.match(appJs, /BoxBot\.STATES\.includes\(rawState\)/);
  assert.match(appJs, /Object\.create\(null\)/);
});

test('boxbot.js loads real boxbot.wasm and enforces canvas size, color, warp, NaN, and destroy bounds', async () => {
  const wasmBytes = readFileSync(join(root, 'web', 'boxbot.wasm'));
  globalThis.fetch = async () => new Response(wasmBytes, { headers: { 'content-type': 'application/wasm' } });
  globalThis.matchMedia = () => ({ matches: true });
  globalThis.window = {
    devicePixelRatio: 2,
    addEventListener: () => {},
  };
  globalThis.document = { hidden: false };
  globalThis.HTMLElement = class MockHTMLElement {};
  globalThis.customElements = { get: () => true, define: () => {} };
  globalThis.HTMLCanvasElement = class MockCanvas {
    constructor() {
      this.width = 0;
      this.height = 0;
      this.style = {};
      this.attrs = new Map();
      this._ctx = {
        setTransform() {}, clearRect() {}, beginPath() {}, moveTo() {}, lineTo() {},
        quadraticCurveTo() {}, bezierCurveTo() {}, closePath() {}, fill() {}, stroke() {},
        save() {}, restore() {}, clip() {},
      };
    }
    getContext() { return this._ctx; }
    setAttribute(k, v) { this.attrs.set(k, v); }
    addEventListener() {}
    removeEventListener() {}
    getBoundingClientRect() { return { left: 0, top: 0, width: 0, height: 0 }; }
    remove() {}
  };

  const { BoxBot } = await import(new URL('../web/boxbot.js', import.meta.url));
  const canvas = new globalThis.HTMLCanvasElement();
  const bot = new BoxBot(canvas, { auto: false, size: 999999 });
  assert.equal(bot.size, 2048);
  assert.equal(canvas.width, 4096);

  assert.throws(() => bot.set({ size: Number.NaN }), /invalid size/);
  assert.throws(() => bot.set({ color: '#ff0000;evil' }), /unknown colou?r/);

  // Zero-width canvas poke and non-finite mouth/warp must not poison or throw
  bot.poke(10, 10);
  bot.setMouth(Number.NaN);
  bot.warp(Number.POSITIVE_INFINITY);
  bot.warp(0.2);

  // Destroyed instance is a safe no-op
  bot.destroy();
  bot.setState('working');
  bot.play('nod');
  bot.set({ size: 100 });
  bot.warp(0.5);
  assert.deepEqual(bot.style, {});
});
