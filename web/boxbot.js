/*
 * boxbot.js - the web face of the Boxbot engine.
 *
 * All motion, physics, and 2D vector display-list generation live in
 * boxbot.wasm (the Rust engine in ../engine). This file loads it, feeds it
 * time and input, and replays the 2D display list onto a Canvas2D context.
 * No dependencies.
 */

const url = new URL('./boxbot.wasm', import.meta.url);
let instance;
try {
  ({ instance } = await WebAssembly.instantiateStreaming(fetch(url), {}));
} catch {
  ({ instance } = await WebAssembly.instantiate(await (await fetch(url)).arrayBuffer(), {}));
}
const wasm = instance.exports;
const UTF8_DECODER = new TextDecoder();
const UTF8_ENCODER = new TextEncoder();

function cstr(ptr) {
  const bytes = new Uint8Array(wasm.memory.buffer);
  if (!ptr || ptr < 0 || ptr >= bytes.length) return '';
  let end = ptr;
  while (end < bytes.length && bytes[end]) end++;
  return UTF8_DECODER.decode(bytes.subarray(ptr, end));
}
const names = (count, name) => Array.from({ length: count() }, (_, i) => cstr(name(i)));

export const STATES = names(wasm.boxbot_state_count, wasm.boxbot_state_name);
export const GESTURES = names(wasm.boxbot_gesture_count, wasm.boxbot_gesture_name);
export const SHAPES = names(wasm.boxbot_shape_count, wasm.boxbot_shape_name);

/** Every adjustable part of the look: { name, key (camelCase), min, max }. A shape is a preset of all of them. */
export const STYLE = names(wasm.boxbot_style_count, wasm.boxbot_style_name).map((name, i) => ({
  name,
  key: name.replace(/_(\w)/g, (_, c) => c.toUpperCase()),
  min: wasm.boxbot_style_min(i),
  max: wasm.boxbot_style_max(i),
}));
const styleIndex = (k) => STYLE.findIndex((s) => s.key === k || s.name === k);

export const COLORS = names(wasm.boxbot_color_count, wasm.boxbot_color_name).map((name, i) => ({
  name,
  hex: '#' + wasm.boxbot_color_rgb(i).toString(16).padStart(6, '0'),
}));

const OP_NAMES = {
  1: 'beginPath',
  2: 'moveTo',
  3: 'lineTo',
  4: 'quadTo',
  5: 'cubicTo',
  6: 'closePath',
  7: 'fill',
  8: 'stroke',
  9: 'save',
  10: 'restore',
  11: 'clip',
};

const OP_ARITY = {
  1: 0,
  2: 2,
  3: 2,
  4: 4,
  5: 6,
  6: 0,
  7: 4,
  8: 5,
  9: 0,
  10: 0,
  11: 0,
};

/** FNV-1a over the UTF-8 bytes of an id: the same seed on every platform. */
function seedOf(id) {
  let h = 2166136261;
  for (const b of UTF8_ENCODER.encode(String(id))) {
    h ^= b;
    h = Math.imul(h, 16777619);
  }
  return h >>> 0;
}

function toRgb(color) {
  const named = COLORS.find((c) => c.name === color);
  let h = String(named ? named.hex : color).trim().replace(/^#/, '');
  if (h.length === 3) h = h.split('').map((c) => c + c).join('');
  if (!/^[0-9a-fA-F]{6}$/.test(h)) throw new Error(`BoxBot: unknown color "${color}"`);
  return parseInt(h, 16) & 0xffffff;
}

const MIN_SIZE = 8;
const MAX_SIZE = 2048;
const MAX_PIXEL_SIZE = 4096;
const MAX_WARP_SECONDS = 600;

/** Replay a 2D vector display list onto a CanvasRenderingContext2D. Returns total op count. */
function paint(ctx, f, n, W) {
  if (!ctx || !f || n <= 0 || !Number.isFinite(W) || W <= 0) return 0;
  ctx.setTransform(1, 0, 0, 1, 0, 0);
  ctx.clearRect(0, 0, W, W);
  ctx.lineJoin = 'round';
  ctx.lineCap = 'round';
  const ch = (v) => Math.round(Math.min(1, Math.max(0, Number.isFinite(v) ? v : 0)) * 255);
  const alpha = (v) => Math.min(1, Math.max(0, Number.isFinite(v) ? v : 0));
  const color = (i) => `rgba(${ch(f[i])},${ch(f[i + 1])},${ch(f[i + 2])},${alpha(f[i + 3])})`;
  const need = (i, k) => {
    if (i + k > n) throw new Error('BoxBot: truncated display list');
  };
  let i = 0;
  let ops = 0;
  let lastFill = '';
  let lastStroke = '';
  let lastLineWidth = -1;
  while (i < n) {
    ops++;
    switch (f[i++]) {
      case 1: ctx.beginPath(); break;
      case 2: need(i, 2); ctx.moveTo(f[i] * W, f[i + 1] * W); i += 2; break;
      case 3: need(i, 2); ctx.lineTo(f[i] * W, f[i + 1] * W); i += 2; break;
      case 4: need(i, 4); ctx.quadraticCurveTo(f[i] * W, f[i + 1] * W, f[i + 2] * W, f[i + 3] * W); i += 4; break;
      case 5: need(i, 6); ctx.bezierCurveTo(f[i] * W, f[i + 1] * W, f[i + 2] * W, f[i + 3] * W, f[i + 4] * W, f[i + 5] * W); i += 6; break;
      case 6: ctx.closePath(); break;
      case 7: {
        need(i, 4);
        const fill = color(i);
        if (fill !== lastFill) {
          ctx.fillStyle = fill;
          lastFill = fill;
        }
        ctx.fill();
        i += 4;
        break;
      }
      case 8: {
        need(i, 5);
        const stroke = color(i);
        if (stroke !== lastStroke) {
          ctx.strokeStyle = stroke;
          lastStroke = stroke;
        }
        const lw = f[i + 4] * W;
        if (lw !== lastLineWidth) {
          ctx.lineWidth = lw;
          lastLineWidth = lw;
        }
        ctx.stroke();
        i += 5;
        break;
      }
      case 9: ctx.save(); lastFill = ''; lastStroke = ''; lastLineWidth = -1; break;
      case 10: ctx.restore(); lastFill = ''; lastStroke = ''; lastLineWidth = -1; break;
      case 11: ctx.clip(); break;
      default: throw new Error('BoxBot: bad display list');
    }
  }
  return ops;
}

/** Decode a flat display list buffer into structured ops and per-opcode counts. */
function decodeDisplayList(f) {
  const counts = {};
  const ops = [];
  let i = 0;
  const n = f.length;
  while (i < n) {
    const code = f[i++];
    const name = OP_NAMES[code] || `op_${code}`;
    const arity = OP_ARITY[code] ?? 0;
    if (i + arity > n) break;
    counts[name] = (counts[name] || 0) + 1;
    const args = [];
    for (let k = 0; k < arity; k++) args.push(f[i + k]);
    ops.push({ code, name, args });
    i += arity;
  }
  return { counts, ops };
}

/* ---------- one ticker and one pointer for every bot on the page ---------- */

const lessMotion = matchMedia('(prefers-reduced-motion: reduce)');

const live = new Set();
const pointer = { x: 0, y: 0, t: -1e9 };
let raf = 0;
let last = 0;
let wired = false;
let layoutEpoch = 1;

function bumpLayoutEpoch() {
  layoutEpoch++;
}

function tick(now) {
  raf = requestAnimationFrame(tick);
  const dt = Math.min(0.05, Math.max(0.001, (now - last) / 1000));
  last = now;
  if (document.hidden) return;
  for (const bot of live) if (bot._visible && !bot._paused) bot._frame(dt);
}

function wire() {
  if (wired) return;
  wired = true;
  window.addEventListener(
    'pointermove',
    (e) => {
      pointer.x = e.clientX;
      pointer.y = e.clientY;
      pointer.t = performance.now();
    },
    { passive: true },
  );
  window.addEventListener('scroll', bumpLayoutEpoch, { passive: true, capture: true });
  window.addEventListener('resize', bumpLayoutEpoch, { passive: true });
}

export class BoxBot {
  static STATES = STATES;
  static GESTURES = GESTURES;
  static SHAPES = SHAPES;
  static COLORS = COLORS;
  static STYLE = STYLE;

  /** FNV-1a seed from an id string, identical across Web, Swift, and C. */
  static seedOf(id) {
    return seedOf(id);
  }

  /** The color and shape that belong to an id, so a bot always looks the same. */
  static fromId(id) {
    const seed = seedOf(id);
    return { color: COLORS[seed % COLORS.length].hex, shape: SHAPES[(seed >>> 9) % SHAPES.length] };
  }

  constructor(target, opts = {}) {
    const el = typeof target === 'string' ? document.querySelector(target) : target;
    if (!el) throw new Error('BoxBot: target element not found');
    this._ownCanvas = !(el instanceof HTMLCanvasElement);
    this.canvas = this._ownCanvas ? el.appendChild(document.createElement('canvas')) : el;
    this.ctx = this.canvas.getContext('2d');

    this.id = opts.id ?? null;
    this.name = opts.name ?? 'Bot';
    this.size = opts.size ?? 160;
    this.followPointer = opts.followPointer ?? true;
    this.interactive = opts.interactive ?? true;
    this.motion = opts.motion ?? 'reduced';
    this.seed = seedOf(opts.seed ?? opts.id ?? Math.random());
    const start = STATES.indexOf(opts.state);
    this._bot = wasm.boxbot_new(this.seed, start < 0 ? STATES.indexOf('idle') : start);
    if (opts.id != null) {
      wasm.boxbot_use_identity(this._bot, seedOf(opts.id));
      Object.assign(this, BoxBot.fromId(opts.id));
    } else {
      this.color = COLORS[0].hex;
      this.shape = SHAPES[0];
    }
    this.compact = false;
    this.blush = false;
    this.tongue = false;
    this.levelHat = true;
    this._state = STATES[wasm.boxbot_state(this._bot)];
    this._syncTarget = this._state;
    this._clock = typeof opts.clock === 'function' ? opts.clock : null;
    this._stateAt = Number.isFinite(+opts.stateAt) ? +opts.stateAt : 0;
    this._look = null;
    this._listeners = new Map();
    this._visible = true;
    this._paused = false;
    this._destroyed = false;

    this._lastOps = 0;
    this._lastFloats = 0;
    this._lastStepUs = 0;
    this._lastDrawUs = 0;
    this._rect = null;
    this._rectEpoch = -1;
    this._drawnBuf = null;
    this._drawnU32 = null;
    this._drawnLen = 0;
    this._drawnPw = 0;

    this.canvas.style.display = 'block';
    this.canvas.style.touchAction = 'manipulation';
    this.canvas.setAttribute('role', 'img');
    this._bind();
    this.set({
      color: opts.color,
      shape: opts.shape,
      compact: opts.compact,
      blush: opts.blush,
      tongue: opts.tongue,
      levelHat: opts.levelHat,
      style: opts.style,
      size: this.size,
    });

    if (opts.auto !== false) {
      wire();
      live.add(this);
      if ('IntersectionObserver' in window) {
        this._io = new IntersectionObserver((entries) => {
          for (const e of entries) this._visible = e.isIntersecting;
        });
        this._io.observe(this.canvas);
      }
      if (!raf) {
        last = performance.now();
        raf = requestAnimationFrame(tick);
      }
    }
  }

  get state() {
    return this._state;
  }

  get target() {
    if (this._destroyed || !this._bot) return this._state;
    return STATES[wasm.boxbot_target(this._bot)];
  }

  /** Telemetry from the most recent frame: display-list op count, float count, and timings in microseconds. */
  get stats() {
    return {
      ops: this._lastOps,
      floats: this._lastFloats,
      stepUs: this._lastStepUs,
      drawUs: this._lastDrawUs,
    };
  }

  /** Return a copy of the current raw Float32Array display list from WASM. */
  getDisplayList() {
    if (this._destroyed || !this._bot) return new Float32Array(0);
    const ptr = wasm.boxbot_draw(this._bot);
    const len = wasm.boxbot_draw_len(this._bot);
    if (!ptr || len <= 0 || ptr + len * 4 > wasm.memory.buffer.byteLength) return new Float32Array(0);
    return new Float32Array(wasm.memory.buffer, ptr, len).slice();
  }

  /** Return decoded display-list ops, per-opcode breakdown, and frame stats for inspection. */
  inspect() {
    const raw = this.getDisplayList();
    const { counts, ops } = decodeDisplayList(raw);
    return {
      ops: ops.length,
      floats: raw.length,
      stepUs: this._lastStepUs,
      drawUs: this._lastDrawUs,
      counts,
      commands: ops,
      raw,
    };
  }

  setState(name, opts = {}) {
    if (this._destroyed || !this._bot) return this;
    const i = STATES.indexOf(name);
    if (i < 0) throw new Error(`BoxBot: unknown state "${name}". Known: ${STATES.join(', ')}`);
    this._syncTarget = name;
    if (Number.isFinite(+opts.stateAt)) this._stateAt = +opts.stateAt;
    if (this._clock && typeof wasm.boxbot_sync === 'function') {
      wasm.boxbot_sync(this._bot, this._clock(), i, this._stateAt);
    } else {
      wasm.boxbot_set_state(this._bot, i, opts.immediate ? 1 : 0);
    }
    this._sync();
    return this;
  }

  /** Deterministically synchronize this bot to a shared clock (serverMs), state name, and state start timestamp (ms). */
  sync(serverMs, state, stateSinceMs = 0) {
    if (this._destroyed || !this._bot) return this;
    const i = typeof state === 'number' ? state : STATES.indexOf(state);
    if (i < 0 || i >= STATES.length) throw new Error(`BoxBot: unknown state "${state}". Known: ${STATES.join(', ')}`);
    this._syncTarget = STATES[i];
    this._stateAt = Number.isFinite(+stateSinceMs) ? +stateSinceMs : 0;
    const t0 = performance.now();
    wasm.boxbot_sync(this._bot, +serverMs, i, this._stateAt);
    this._lastStepUs = (performance.now() - t0) * 1000;
    this._sync();
    this._draw();
    return this;
  }

  setSync(clock, stateAt) {
    this._clock = typeof clock === 'function' ? clock : null;
    if (Number.isFinite(+stateAt)) this._stateAt = +stateAt;
    return this;
  }

  play(name) {
    if (this._destroyed || !this._bot) return this;
    const i = GESTURES.indexOf(name);
    if (i < 0) throw new Error(`BoxBot: unknown gesture "${name}". Known: ${GESTURES.join(', ')}`);
    wasm.boxbot_play(this._bot, i);
    return this;
  }

  lookAt(x, y) {
    this._look = x == null || !Number.isFinite(+x) || !Number.isFinite(+y) ? null : { x: +x, y: +y };
    return this;
  }

  setMouth(level) {
    if (this._destroyed || !this._bot) return this;
    const v = +level;
    if (!Number.isFinite(v)) return this;
    wasm.boxbot_set_mouth(this._bot, Math.min(1, Math.max(0, v)));
    return this;
  }

  poke(clientX, clientY) {
    if (this._destroyed || !this._bot) return this;
    const r = this.canvas.getBoundingClientRect();
    if (!(r.width > 0) || !(r.height > 0)) return this;
    const nx = (clientX - r.left) / r.width;
    const ny = (clientY - r.top) / r.height;
    if (!Number.isFinite(nx) || !Number.isFinite(ny)) return this;
    wasm.boxbot_poke(this._bot, nx, ny);
    this._fire('poke', { state: this._state });
    return this;
  }

  set(opts = {}) {
    if (this._destroyed || !this._bot) return this;
    if (opts.color != null) {
      const n = toRgb(opts.color);
      wasm.boxbot_set_color(this._bot, n);
      this.color = '#' + n.toString(16).padStart(6, '0');
    }
    if (opts.shape != null) {
      const i = SHAPES.indexOf(opts.shape);
      if (i < 0) throw new Error(`BoxBot: unknown shape "${opts.shape}". Known: ${SHAPES.join(', ')}`);
      wasm.boxbot_set_shape(this._bot, i);
      this.shape = opts.shape;
    }
    if (opts.compact != null) {
      this.compact = !!opts.compact;
      wasm.boxbot_set_compact(this._bot, this.compact ? 1 : 0);
    }
    if (opts.blush != null) {
      this.blush = !!opts.blush;
      wasm.boxbot_set_blush(this._bot, this.blush ? 1 : 0);
    }
    if (opts.tongue != null) {
      this.tongue = !!opts.tongue;
      wasm.boxbot_set_tongue(this._bot, this.tongue ? 1 : 0);
    }
    if (opts.style != null) {
      for (const [k, v] of Object.entries(opts.style)) {
        const i = styleIndex(k);
        if (i < 0) throw new Error(`BoxBot: unknown style "${k}". Known: ${STYLE.map((s) => s.key).join(', ')}`);
        const num = +v;
        if (!Number.isFinite(num)) continue;
        wasm.boxbot_set_style(this._bot, i, num);
      }
    }
    if (opts.levelHat != null) {
      this.levelHat = !!opts.levelHat;
      wasm.boxbot_set_level_hat(this._bot, this.levelHat ? 1 : 0);
    }
    if (opts.followPointer != null) this.followPointer = !!opts.followPointer;
    if (opts.interactive != null) this.interactive = !!opts.interactive;
    if (opts.motion != null) this.motion = opts.motion;
    if (opts.name != null) this.name = opts.name;
    if (opts.size != null) {
      const raw = +opts.size;
      if (!Number.isFinite(raw)) throw new Error(`BoxBot: invalid size "${opts.size}"`);
      this.size = Math.min(MAX_SIZE, Math.max(MIN_SIZE, raw));
      this._syncBackingStore();
    }
    this.canvas.style.cursor = this.interactive ? 'pointer' : '';
    this._applyMotion();
    this._label();
    this._draw();
    return this;
  }

  _syncBackingStore() {
    const dpr = Math.min(3, window.devicePixelRatio || 1);
    this._pw = Math.min(MAX_PIXEL_SIZE, Math.max(16, Math.round(this.size * dpr)));
    if (this.canvas.width !== this._pw || this.canvas.height !== this._pw) {
      this.canvas.width = this._pw;
      this.canvas.height = this._pw;
      this._drawnLen = 0;
    }
    this.canvas.style.width = `${this.size}px`;
    this.canvas.style.height = `${this.size}px`;
    this._rectEpoch = -1;
  }

  get style() {
    if (this._destroyed || !this._bot) return {};
    return Object.fromEntries(STYLE.map((s, i) => [s.key, wasm.boxbot_style(this._bot, i)]));
  }

  on(type, fn) {
    if (!this._listeners.has(type)) this._listeners.set(type, new Set());
    this._listeners.get(type).add(fn);
    return () => this._listeners.get(type)?.delete(fn);
  }

  warp(seconds) {
    if (this._destroyed || !this._bot) return this;
    const total = +seconds;
    if (!Number.isFinite(total) || total <= 0) return this;
    const capped = Math.min(MAX_WARP_SECONDS, total);
    for (let t = 0; t < capped - 1e-9; t += 1 / 60) wasm.boxbot_step(this._bot, Math.min(1 / 60, capped - t));
    this._sync();
    this._draw();
    return this;
  }

  pause() {
    this._paused = true;
    return this;
  }

  resume() {
    this._paused = false;
    return this;
  }

  destroy() {
    if (this._destroyed) return;
    this._destroyed = true;
    live.delete(this);
    this._io?.disconnect();
    this.canvas.removeEventListener('pointerdown', this._onDown);
    this.canvas.removeEventListener('pointermove', this._onMove);
    if (this._ownCanvas) this.canvas.remove();
    wasm.boxbot_free(this._bot);
    this._bot = 0;
    if (!live.size && raf) {
      cancelAnimationFrame(raf);
      raf = 0;
    }
  }

  _bind() {
    this._onDown = (e) => {
      if (this.interactive) this.poke(e.clientX, e.clientY);
    };
    this._onMove = (e) => {
      if (!this.interactive || this._destroyed || !this._bot || !(this.size > 0)) return;
      const dist = Math.hypot(e.movementX || 0, e.movementY || 0) / this.size;
      if (Number.isFinite(dist)) wasm.boxbot_pet(this._bot, dist);
    };
    this.canvas.addEventListener('pointerdown', this._onDown);
    this.canvas.addEventListener('pointermove', this._onMove, { passive: true });
  }

  _label() {
    this.canvas.setAttribute('aria-label', `${this.name} is ${this._state}`);
  }

  _fire(type, detail) {
    const set = this._listeners.get(type);
    if (set) for (const fn of set) fn(detail);
  }

  _sync() {
    const now = STATES[wasm.boxbot_state(this._bot)];
    if (now === this._state) return;
    const previous = this._state;
    this._state = now;
    this._label();
    this._fire('state', { state: now, previous });
  }

  _applyMotion() {
    const full = this.motion === 'full' || (this.motion === 'auto' && !lessMotion.matches);
    if (full === this._full) return;
    this._full = full;
    wasm.boxbot_set_reduced_motion(this._bot, full ? 0 : 1);
  }

  _getRect() {
    if (this._rectEpoch !== layoutEpoch || !this._rect) {
      this._rect = this.canvas.getBoundingClientRect();
      this._rectEpoch = layoutEpoch;
    }
    return this._rect;
  }

  _frame(dt) {
    if (this._destroyed || !this._bot || !Number.isFinite(dt)) return;
    this._applyMotion();
    const follow = this.followPointer && performance.now() - pointer.t < 5000;
    if (follow || this._look) {
      const r = this._getRect();
      if (r.width > 0) {
        const cx = r.left + r.width / 2;
        const cy = r.top + r.height * 0.58;
        wasm.boxbot_set_pointer(this._bot, (pointer.x - cx) / r.width, (pointer.y - cy) / r.width, follow ? 1 : 0);
        if (this._look) wasm.boxbot_set_look(this._bot, (this._look.x - cx) / r.width, (this._look.y - cy) / r.width, 1);
        else wasm.boxbot_set_look(this._bot, 0, 0, 0);
      } else {
        wasm.boxbot_set_pointer(this._bot, 0, 0, 0);
        wasm.boxbot_set_look(this._bot, 0, 0, 0);
      }
    } else {
      wasm.boxbot_set_pointer(this._bot, 0, 0, 0);
      wasm.boxbot_set_look(this._bot, 0, 0, 0);
    }
    const t0 = performance.now();
    if (this._clock && typeof wasm.boxbot_sync === 'function') {
      const idx = STATES.indexOf(this._syncTarget);
      wasm.boxbot_sync(this._bot, this._clock(), idx < 0 ? 2 : idx, this._stateAt);
    } else {
      wasm.boxbot_step(this._bot, dt);
    }
    this._lastStepUs = (performance.now() - t0) * 1000;
    this._sync();
    this._draw();
  }

  _draw() {
    if (!this._pw || this._destroyed || !this._bot || !this.ctx) return;
    const t0 = performance.now();
    const ptr = wasm.boxbot_draw(this._bot);
    const len = wasm.boxbot_draw_len(this._bot);
    if (!ptr || len <= 0 || ptr + len * 4 > wasm.memory.buffer.byteLength) return;
    this._lastFloats = len;

    // Skip full Canvas2D clear + path rasterization when the WASM display list bits did not change.
    const liveU32 = new Uint32Array(wasm.memory.buffer, ptr, len);
    if (this._drawnPw === this._pw && this._drawnLen === len && this._drawnU32) {
      let same = true;
      const prev = this._drawnU32;
      for (let k = 0; k < len; k++) {
        if (liveU32[k] !== prev[k]) {
          same = false;
          break;
        }
      }
      if (same) {
        this._lastDrawUs = 0;
        return;
      }
    }

    this._lastOps = paint(this.ctx, new Float32Array(wasm.memory.buffer, ptr, len), len, this._pw);
    if (!this._drawnBuf || this._drawnBuf.length < len) {
      this._drawnBuf = new Float32Array(len);
      this._drawnU32 = new Uint32Array(this._drawnBuf.buffer);
    }
    this._drawnU32.set(liveU32);
    this._drawnLen = len;
    this._drawnPw = this._pw;
    this._lastDrawUs = (performance.now() - t0) * 1000;
  }
}

export function createBot(target, opts) {
  return new BoxBot(target, opts);
}

/* ---------- <box-bot state="working" bot-id="kiste" size="96"> ---------- */

if (!customElements.get('box-bot')) {
  class BoxBotElement extends HTMLElement {
    static observedAttributes = [
      'state',
      'color',
      'shape',
      'size',
      'compact',
      'blush',
      'tongue',
      'level-hat',
      'follow-pointer',
      'name',
    ];

    connectedCallback() {
      if (this.bot) return;
      const a = (n) => this.getAttribute(n);
      this.style.display = this.style.display || 'inline-block';
      this.bot = new BoxBot(this, {
        id: a('bot-id') ?? undefined,
        name: a('name') ?? undefined,
        color: a('color') ?? undefined,
        shape: a('shape') ?? undefined,
        size: a('size') ? +a('size') : undefined,
        state: a('state') ?? undefined,
        compact: this.hasAttribute('compact'),
        blush: this.hasAttribute('blush'),
        tongue: this.hasAttribute('tongue'),
        levelHat: a('level-hat') !== 'false',
        followPointer: a('follow-pointer') !== 'false',
      });
    }

    disconnectedCallback() {
      this.bot?.destroy();
      this.bot = null;
    }

    attributeChangedCallback(name, _old, value) {
      if (!this.bot) return;
      if (name === 'state') {
        if (value) this.bot.setState(value);
      } else if (name === 'compact' || name === 'blush' || name === 'tongue') this.bot.set({ [name]: value != null });
      else if (name === 'level-hat') this.bot.set({ levelHat: value !== 'false' });
      else if (name === 'follow-pointer') this.bot.set({ followPointer: value !== 'false' });
      else if (name === 'size') this.bot.set({ size: +value });
      else this.bot.set({ [name]: value });
    }

    setState(...args) {
      this.bot?.setState(...args);
      return this;
    }

    play(...args) {
      this.bot?.play(...args);
      return this;
    }
  }
  customElements.define('box-bot', BoxBotElement);
}

export default BoxBot;
