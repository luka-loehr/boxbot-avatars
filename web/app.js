// Boxbot interactive showcase: stage, controls, live code & display-list inspector,
// deterministic sync, 12-bot fleet gallery, and real-world size/chat contexts.
import { BoxBot } from './boxbot.js';

const $ = (id) => document.getElementById(id);

const CAPTIONS = {
  asleep: 'asleep',
  waking: 'waking up...',
  idle: '',
  listening: 'listening...',
  thinking: 'thinking...',
  working: 'working on it...',
  talking: 'telling you something',
  delivering: 'here you go',
  done: 'done!',
  stuck: 'hit a problem',
  asking: 'quick question',
};

const KEY_STATES = [
  'asleep',
  'idle',
  'listening',
  'thinking',
  'working',
  'talking',
  'delivering',
  'done',
  'stuck',
];

const main = new BoxBot($('main'), { size: 360, name: 'Boxbot' });
const others = [];
const small = [];
const syncBots = [];
let activeMember = null;

// Cache default style presets per shape so code snippets only emit overrides
const SHAPE_DEFAULTS = Object.create(null);
{
  const probeCanvas = document.createElement('canvas');
  const probe = new BoxBot(probeCanvas, { auto: false, size: 64 });
  for (const sh of BoxBot.SHAPES) {
    probe.set({ shape: sh });
    SHAPE_DEFAULTS[sh] = { ...probe.style };
  }
  probe.destroy();
}

const targets = () => {
  if ($('all').checked) return [main, ...others];
  if (activeMember) return [main, activeMember.bot];
  return [main];
};

let scriptTimers = [];
const stopScript = () => {
  scriptTimers.forEach(clearTimeout);
  scriptTimers = [];
};

function makeButton(parent, label, onClick, cls) {
  const b = document.createElement('button');
  b.type = 'button';
  b.textContent = label;
  if (cls) b.className = cls;
  b.addEventListener('click', onClick);
  parent.append(b);
  return b;
}

/* ---------- States (all 11) ---------- */

const stateButtons = {};
for (const s of BoxBot.STATES) {
  const b = document.createElement('button');
  b.type = 'button';
  b.setAttribute('aria-pressed', 'false');
  b.dataset.state = s;
  const keyIdx = KEY_STATES.indexOf(s);
  b.append(document.createTextNode(s));
  if (keyIdx >= 0) {
    const k = document.createElement('span');
    k.className = 'key-hint';
    k.setAttribute('aria-hidden', 'true');
    k.textContent = String(keyIdx + 1);
    b.append(k);
  }
  b.addEventListener('click', () => {
    stopScript();
    targets().forEach((bot) => bot.setState(s));
    show();
    renderCode();
  });
  $('states').append(b);
  stateButtons[s] = b;
}

function show() {
  const s = main.state;
  const t = main.target;
  $('now').textContent = s === t ? s : `${s} -> ${t}`;
  $('caption').textContent = CAPTIONS[s] ?? '';
  for (const [name, b] of Object.entries(stateButtons)) {
    b.setAttribute('aria-pressed', String(name === t));
  }
}
main.on('state', () => {
  show();
  renderCode();
});

/* ---------- Gestures (all 18) ---------- */

for (const g of BoxBot.GESTURES) {
  makeButton($('gestures'), g, () => {
    targets().forEach((bot) => bot.play(g));
  });
}

/* ---------- Colors (12 swatches + custom hex) ---------- */

const swatches = [];
const custom = document.createElement('input');
const hexReadout = document.createElement('span');
hexReadout.className = 'hex-readout';

function paintSwatches() {
  for (const b of swatches) {
    b.setAttribute('aria-pressed', String(b.dataset.hex === main.color));
  }
  custom.value = main.color;
  hexReadout.textContent = main.color;
}

for (const c of BoxBot.COLORS) {
  const b = makeButton(
    $('colors'),
    '',
    () => {
      targets().forEach((bot) => bot.set({ color: c.hex }));
      paintSwatches();
      renderCode();
    },
    'swatch',
  );
  b.style.background = c.hex;
  b.style.setProperty('--c', c.hex);
  b.dataset.hex = c.hex;
  b.title = `${c.name} (${c.hex})`;
  b.setAttribute('aria-label', c.name);
  swatches.push(b);
}

custom.type = 'color';
custom.id = 'custom';
custom.setAttribute('aria-label', 'Custom hex color');
custom.addEventListener('input', () => {
  targets().forEach((bot) => bot.set({ color: custom.value }));
  paintSwatches();
  renderCode();
});
$('colors').append(custom, hexReadout);

/* ---------- Shapes (all 5) ---------- */

const shapeButtons = BoxBot.SHAPES.map((s) => {
  const b = makeButton($('shapes'), s, () => {
    targets().forEach((bot) => bot.set({ shape: s }));
    paintShapes();
    renderCode();
  });
  b.dataset.shape = s;
  return b;
});

function paintShapes() {
  for (const b of shapeButtons) {
    b.setAttribute('aria-pressed', String(b.dataset.shape === main.shape));
  }
  paintStyle();
}

/* ---------- Style (all 11 sliders + shadow checkbox + reset) ---------- */

const LABELS = {
  width: 'Width',
  height: 'Height',
  corner: 'Box corners',
  hat: 'Hat height',
  hatRound: 'Hat top corners',
  hatFoot: 'Hat bottom corners',
  overhang: 'Hat overhang',
  eyes: 'Eye size',
  eyeGap: 'Eye spacing',
  mouth: 'Mouth size',
  line: 'Line weight',
};

const sliders = {};
for (const s of BoxBot.STYLE) {
  if (s.key === 'shadow') continue;
  const id = `style-${s.key}`;
  const label = document.createElement('label');
  label.htmlFor = id;
  label.textContent = LABELS[s.key] ?? s.key;
  const input = document.createElement('input');
  Object.assign(input, {
    type: 'range',
    id,
    min: s.min,
    max: s.max,
    step: (s.max - s.min) / 200,
  });
  const out = document.createElement('output');
  out.htmlFor = id;
  input.addEventListener('input', () => {
    const val = +input.value;
    targets().forEach((bot) => bot.set({ style: { [s.key]: val } }));
    out.textContent = val.toFixed(s.max > 10 ? 0 : 2);
    renderCode();
  });
  sliders[s.key] = { input, out, s };
  $('style').append(label, input, out);
}

function paintStyle() {
  const now = main.style;
  for (const { input, out, s } of Object.values(sliders)) {
    input.value = now[s.key];
    out.textContent = now[s.key].toFixed(s.max > 10 ? 0 : 2);
  }
  $('shadow').checked = now.shadow > 0.5;
}

$('shadow').addEventListener('change', (e) => {
  targets().forEach((bot) => bot.set({ style: { shadow: e.target.checked ? 1 : 0 } }));
  renderCode();
});

$('reset').addEventListener('click', () => {
  targets().forEach((bot) => bot.set({ shape: bot.shape }));
  paintStyle();
  renderCode();
});

/* ---------- Options ---------- */

const everyBot = () => [main, ...others, ...small];

$('blush').addEventListener('change', (e) => {
  everyBot().forEach((b) => b.set({ blush: e.target.checked }));
  renderCode();
});
$('tongue').addEventListener('change', (e) => {
  everyBot().forEach((b) => b.set({ tongue: e.target.checked }));
  renderCode();
});
$('level').addEventListener('change', (e) => {
  everyBot().forEach((b) => b.set({ levelHat: e.target.checked }));
  renderCode();
});
$('follow').addEventListener('change', (e) => {
  [main, ...others].forEach((b) => b.set({ followPointer: e.target.checked }));
  renderCode();
});
$('reduced').addEventListener('change', (e) => {
  everyBot().forEach((b) => b.set({ motion: e.target.checked ? 'reduced' : 'full' }));
  renderCode();
});

/* ---------- Stage Background Switcher ---------- */

for (const b of document.querySelectorAll('[data-back]')) {
  b.addEventListener('click', () => {
    $('stage').className = `stage ${b.dataset.back}`.trim();
    for (const o of document.querySelectorAll('[data-back]')) {
      o.setAttribute('aria-pressed', String(o === b));
    }
  });
}

/* ---------- Choreography ---------- */

$('task').addEventListener('click', () => {
  stopScript();
  const bots = targets();
  const at = (seconds, fn) => scriptTimers.push(setTimeout(fn, seconds * 1000));
  const all = (s) => bots.forEach((b) => b.setState(s));
  bots.forEach((b) => b.setState('asleep', { immediate: true }));
  at(1.4, () => all('listening'));
  at(3.6, () => all('thinking'));
  at(5.8, () => all('working'));
  at(9.6, () => all('talking'));
  at(12.0, () => all('working'));
  at(14.8, () => all('delivering'));
  at(17.4, () => all('done'));
  at(22.0, () => all('asleep'));
});

$('chaos').addEventListener('click', () => {
  stopScript();
  const names = BoxBot.STATES.filter((s) => s !== 'waking');
  for (let i = 0; i < 40; i++) {
    scriptTimers.push(
      setTimeout(() => {
        const s = names[(Math.random() * names.length) | 0];
        targets().forEach((b) => b.setState(s));
        if (i % 5 === 0) {
          const g = BoxBot.GESTURES[(Math.random() * BoxBot.GESTURES.length) | 0];
          targets().forEach((b) => b.play(g));
        }
      }, i * 150),
    );
  }
  scriptTimers.push(
    setTimeout(() => targets().forEach((b) => b.setState('idle')), 40 * 150 + 200),
  );
});

function randomizeBot() {
  stopScript();
  const color = BoxBot.COLORS[(Math.random() * BoxBot.COLORS.length) | 0].hex;
  const shape = BoxBot.SHAPES[(Math.random() * BoxBot.SHAPES.length) | 0];
  const playable = BoxBot.STATES.filter((s) => s !== 'waking');
  const state = playable[(Math.random() * playable.length) | 0];
  const blush = Math.random() < 0.35;
  const tongue = Math.random() < 0.25;
  const levelHat = Math.random() < 0.8;

  targets().forEach((b) => {
    b.set({ color, shape, blush, tongue, levelHat });
    b.setState(state);
  });
  $('blush').checked = blush;
  $('tongue').checked = tongue;
  $('level').checked = levelHat;
  paintSwatches();
  paintShapes();
  show();
  renderCode();
}

$('randomize').addEventListener('click', randomizeBot);

/* ---------- Keyboard Shortcuts (1-9 states, Space poke, R randomize) ---------- */

window.addEventListener('keydown', (e) => {
  const tag = e.target?.tagName;
  if (tag === 'INPUT' || tag === 'TEXTAREA' || tag === 'SELECT' || e.metaKey || e.ctrlKey || e.altKey) return;
  if (e.key >= '1' && e.key <= '9') {
    const s = KEY_STATES[Number(e.key) - 1];
    if (s) {
      e.preventDefault();
      stopScript();
      targets().forEach((b) => b.setState(s));
      show();
      renderCode();
    }
  } else if (e.code === 'Space' && tag !== 'BUTTON' && tag !== 'A') {
    e.preventDefault();
    const r = main.canvas.getBoundingClientRect();
    main.poke(r.left + r.width * 0.5, r.top + r.height * 0.58);
  } else if (e.key === 'r' || e.key === 'R') {
    e.preventDefault();
    randomizeBot();
  }
});

/* ---------- Live Code & Export Panel ---------- */

let codeLang = 'js';

function getStyleOverrides() {
  const current = main.style;
  const base = SHAPE_DEFAULTS[main.shape] || {};
  const diff = [];
  for (const s of BoxBot.STYLE) {
    const cur = current[s.key];
    const def = base[s.key];
    if (Math.abs(cur - def) > (s.max > 10 ? 0.5 : 0.015)) {
      diff.push({ ...s, value: cur });
    }
  }
  return diff;
}

function formatNum(v, max) {
  return max > 10 ? String(Math.round(v)) : Number(v.toFixed(2)).toString();
}

function buildSnippet(lang) {
  const hex = main.color;
  const rgbHex = '0x' + hex.slice(1);
  const shape = main.shape;
  const state = main.target;
  const blush = main.blush;
  const tongue = main.tongue;
  const levelHat = main.levelHat;
  const follow = main.followPointer;
  const reduced = main.motion === 'reduced';
  const overrides = getStyleOverrides();

  if (lang === 'js') {
    const opts = [`size: 160`, `color: '${hex}'`, `shape: '${shape}'`];
    if (state !== 'idle') opts.push(`state: '${state}'`);
    if (blush) opts.push(`blush: true`);
    if (tongue) opts.push(`tongue: true`);
    if (!levelHat) opts.push(`levelHat: false`);
    if (!follow) opts.push(`followPointer: false`);
    if (!reduced) opts.push(`motion: 'full'`);
    if (overrides.length) {
      const pairs = overrides.map((o) => `${o.key}: ${o.key === 'shadow' ? (o.value > 0.5 ? 1 : 0) : formatNum(o.value, o.max)}`);
      opts.push(`style: { ${pairs.join(', ')} }`);
    }
    return [
      `import { BoxBot } from './boxbot.js';`,
      ``,
      `const bot = new BoxBot('#avatar', {`,
      `  ${opts.join(',\n  ')}`,
      `});`,
      `bot.setState('${state}');`,
    ].join('\n');
  }

  if (lang === 'swift') {
    const lines = [
      `let bot = BoxBot(rgb: ${rgbHex}, shape: "${shape}")`,
    ];
    if (blush) lines.push(`bot.setBlush(true)`);
    if (tongue) lines.push(`bot.setTongue(true)`);
    if (!levelHat) lines.push(`bot.setLevelHat(false)`);
    if (!reduced) lines.push(`bot.setReducedMotion(false)`);
    for (const o of overrides) {
      const val = o.key === 'shadow' ? (o.value > 0.5 ? '1' : '0') : formatNum(o.value, o.max);
      lines.push(`bot.setStyle("${o.name}", ${val})`);
    }
    lines.push(`bot.setState("${state}")`);
    lines.push(``);
    lines.push(`// Inside TimelineView / SwiftUI Canvas:`);
    lines.push(`bot.step(dt)`);
    lines.push(`bot.draw(in: cgContext, size: 160)`);
    return lines.join('\n');
  }

  // C FFI
  const shapeIdx = BoxBot.SHAPES.indexOf(shape);
  const stateIdx = BoxBot.STATES.indexOf(state);
  const lines = [
    `#include "boxbot.h"`,
    ``,
    `boxbot_t *bot = boxbot_new(1, ${stateIdx}); /* ${state} */`,
    `boxbot_set_color(bot, ${rgbHex});`,
    `boxbot_set_shape(bot, ${shapeIdx}); /* ${shape} */`,
  ];
  if (blush) lines.push(`boxbot_set_blush(bot, 1);`);
  if (tongue) lines.push(`boxbot_set_tongue(bot, 1);`);
  if (!levelHat) lines.push(`boxbot_set_level_hat(bot, 0);`);
  if (!reduced) lines.push(`boxbot_set_reduced_motion(bot, 0);`);
  for (const o of overrides) {
    const idx = BoxBot.STYLE.findIndex((s) => s.key === o.key);
    const val = o.key === 'shadow' ? (o.value > 0.5 ? '1.0f' : '0.0f') : `${formatNum(o.value, o.max)}f`;
    lines.push(`boxbot_set_style(bot, ${idx}, ${val}); /* ${o.name} */`);
  }
  lines.push(`boxbot_step(bot, dt);`);
  lines.push(`const float *ops = boxbot_draw(bot);`);
  lines.push(`uint32_t len = boxbot_draw_len(bot);`);
  return lines.join('\n');
}

function renderCode() {
  $('code-out').textContent = buildSnippet(codeLang);
}

for (const tab of document.querySelectorAll('[data-lang]')) {
  tab.addEventListener('click', () => {
    codeLang = tab.dataset.lang;
    for (const o of document.querySelectorAll('[data-lang]')) {
      o.setAttribute('aria-selected', String(o === tab));
    }
    renderCode();
  });
}

$('copy-code').addEventListener('click', async () => {
  const btn = $('copy-code');
  try {
    await navigator.clipboard.writeText($('code-out').textContent);
    btn.textContent = 'Copied';
    setTimeout(() => { btn.textContent = 'Copy'; }, 1200);
  } catch {
    btn.textContent = 'Copy failed';
    setTimeout(() => { btn.textContent = 'Copy'; }, 1200);
  }
});

$('export-png').addEventListener('click', () => {
  const a = document.createElement('a');
  a.href = main.canvas.toDataURL('image/png');
  a.download = `boxbot-${main.shape}-${main.state}.png`;
  a.click();
});

let inspectorOpen = false;
$('toggle-inspector').addEventListener('click', () => {
  inspectorOpen = !inspectorOpen;
  $('inspector').hidden = !inspectorOpen;
  $('toggle-inspector').setAttribute('aria-expanded', String(inspectorOpen));
  if (inspectorOpen) updateInspector();
});

function updateInspector() {
  if (!inspectorOpen) return;
  const info = main.inspect();
  $('insp-summary').textContent = `${info.ops} ops / ${info.floats} floats`;
  $('insp-timing').textContent = `step ${Math.round(info.stepUs)} us / draw ${Math.round(info.drawUs)} us`;
  const countsEl = $('insp-counts');
  countsEl.textContent = '';
  for (const [opName, count] of Object.entries(info.counts)) {
    const chip = document.createElement('span');
    chip.className = 'op-chip';
    const lab = document.createElement('span');
    lab.textContent = opName;
    chip.append(lab, document.createTextNode(String(count)));
    countsEl.append(chip);
  }
  const preview = info.commands.slice(0, 32).map((c, idx) => {
    const args = c.args.map((v) => v.toFixed(3)).join(', ');
    return `${String(idx).padStart(2, '0')}  ${c.name.padEnd(10, ' ')} ${args}`;
  });
  if (info.commands.length > 32) {
    preview.push(`... (${info.commands.length - 32} more ops)`);
  }
  $('insp-ops').textContent = preview.join('\n');
}

/* ---------- Live Telemetry + FPS Loop ---------- */

let fpsFrames = 0;
let fpsLast = performance.now();
let telLast = 0;

function telemetryLoop(now) {
  requestAnimationFrame(telemetryLoop);
  fpsFrames++;
  if (now - fpsLast >= 500) {
    const fps = Math.round((fpsFrames * 1000) / (now - fpsLast));
    $('tel-fps').textContent = String(fps);
    fpsFrames = 0;
    fpsLast = now;
  }
  if (now - telLast >= 180) {
    telLast = now;
    const st = main.stats;
    $('tel-ops').textContent = String(st.ops);
    const stepText = st.stepUs < 1 ? '<100 us' : `${Math.round(st.stepUs)} us`;
    $('tel-step').textContent = stepText;
    if (inspectorOpen) updateInspector();
  }
}
requestAnimationFrame(telemetryLoop);

/* ---------- Deterministic Sync Section (4 Boxbots via boxbot_sync) ---------- */

const SYNC_STATES = ['working', 'talking', 'thinking', 'listening', 'done', 'stuck', 'asking', 'asleep', 'idle'];
const SYNC_INSTANCES = [
  { id: 'A', label: 'Instance A', rateLabel: '60 fps', divisor: 1, useOffset: false },
  { id: 'B', label: 'Instance B', rateLabel: '30 fps', divisor: 2, useOffset: false },
  { id: 'C', label: 'Instance C', rateLabel: '15 fps', divisor: 4, useOffset: false },
  { id: 'D', label: 'Instance D', rateLabel: '60 fps + offset', divisor: 1, useOffset: true },
];

let syncPlaying = true;
let syncState = 'working';
let syncClockMs = 4000;
let syncStateAtMs = 0;
let syncOffsetMs = 0;
let syncFrameCount = 0;
let syncPrevNow = performance.now();
const syncEntries = [];

const syncStateBtns = [];
for (const s of SYNC_STATES) {
  const b = makeButton(
    $('sync-states'),
    s,
    () => {
      syncState = s;
      syncStateAtMs = syncClockMs;
      for (const btn of syncStateBtns) {
        btn.setAttribute('aria-pressed', String(btn.dataset.state === syncState));
      }
      stepSyncAll(true);
    },
    'small',
  );
  b.dataset.state = s;
  b.setAttribute('aria-label', `Sync ${s}`);
  b.setAttribute('aria-pressed', String(s === syncState));
  syncStateBtns.push(b);
}

for (const cfg of SYNC_INSTANCES) {
  const card = document.createElement('div');
  card.className = 'sync-card';
  const holder = document.createElement('div');
  const bot = new BoxBot(holder, {
    auto: false,
    size: 132,
    seed: 'sync-demo',
    color: '#f2541b',
    shape: 'cube',
    motion: 'full',
    followPointer: false,
    interactive: false,
    name: cfg.label,
  });
  const meta = document.createElement('div');
  meta.className = 'sync-meta';
  const title = document.createElement('span');
  title.className = 'sync-title';
  title.textContent = cfg.label;
  const sub = document.createElement('span');
  sub.className = 'sync-sub';
  sub.textContent = cfg.rateLabel;
  meta.append(title, sub);
  card.append(holder, meta);
  $('sync-grid').append(card);
  syncBots.push(bot);
  syncEntries.push({ cfg, bot, sub });
}

function stepSyncAll(force = false) {
  syncFrameCount++;
  for (const entry of syncEntries) {
    if (!force && syncFrameCount % entry.cfg.divisor !== 0) continue;
    const t = entry.cfg.useOffset ? syncClockMs + syncOffsetMs : syncClockMs;
    entry.bot.sync(t, syncState, syncStateAtMs);
    if (entry.cfg.useOffset) {
      entry.sub.textContent = syncOffsetMs === 0 ? '60 fps / +0 ms' : `60 fps / +${syncOffsetMs} ms`;
    } else {
      entry.sub.textContent = `${entry.cfg.rateLabel} / ${entry.bot.stats.ops} ops`;
    }
  }
  $('sync-clock').textContent = `t = ${(syncClockMs / 1000).toFixed(2)} s`;
}

$('sync-toggle').addEventListener('click', () => {
  syncPlaying = !syncPlaying;
  $('sync-toggle').textContent = syncPlaying ? 'Pause' : 'Play';
  $('sync-toggle').setAttribute('aria-pressed', String(syncPlaying));
  syncPrevNow = performance.now();
});

for (const btn of document.querySelectorAll('[data-offset]')) {
  btn.addEventListener('click', () => {
    syncOffsetMs = Number(btn.dataset.offset);
    for (const o of document.querySelectorAll('[data-offset]')) {
      o.setAttribute('aria-pressed', String(o === btn));
    }
    stepSyncAll(true);
  });
}

$('sync-reset').addEventListener('click', () => {
  syncClockMs = 0;
  syncStateAtMs = 0;
  stepSyncAll(true);
});

stepSyncAll(true);

function syncLoop(now) {
  requestAnimationFrame(syncLoop);
  const dtMs = Math.min(50, Math.max(0, now - syncPrevNow));
  syncPrevNow = now;
  if (syncPlaying && !document.hidden) {
    syncClockMs += dtMs;
    stepSyncAll(false);
  }
}
requestAnimationFrame(syncLoop);

/* ---------- Full Fleet Gallery (12 distinct Boxbots) ---------- */

const FLEET = [
  { id: 'ada', color: 'violet', shape: 'cube', state: 'working' },
  { id: 'milo', color: 'sun', shape: 'soft', state: 'asking' },
  { id: 'juno', color: 'sky', shape: 'tall', state: 'talking' },
  { id: 'pico', color: 'teal', shape: 'crate', state: 'listening' },
  { id: 'nova', color: 'pink', shape: 'wide', state: 'stuck' },
  { id: 'otis', color: 'leaf', shape: 'cube', state: 'thinking' },
  { id: 'remy', color: 'amber', shape: 'soft', state: 'delivering' },
  { id: 'kiki', color: 'rose', shape: 'crate', state: 'idle' },
  { id: 'zoe', color: 'orange', shape: 'tall', state: 'working' },
  { id: 'finn', color: 'indigo', shape: 'wide', state: 'asleep' },
  { id: 'clio', color: 'sand', shape: 'soft', state: 'listening' },
  { id: 'theo', color: 'slate', shape: 'cube', state: 'thinking' },
];

const fleetCards = [];

function inspectFleetMember(member) {
  activeMember = member;
  for (const m of fleetCards) {
    m.el.setAttribute('aria-pressed', String(m === member));
  }
  main.set({
    name: member.def.id,
    color: member.bot.color,
    shape: member.bot.shape,
    style: member.bot.style,
  });
  main.setState(member.bot.target);
  $('stage-target').textContent = `Stage: ${member.def.id} (${member.bot.shape})`;
  paintSwatches();
  paintShapes();
  show();
  renderCode();
}

for (const def of FLEET) {
  const el = document.createElement('div');
  el.className = 'member';
  el.setAttribute('role', 'button');
  el.setAttribute('aria-pressed', 'false');
  el.tabIndex = 0;

  const bot = new BoxBot(el, {
    name: def.id,
    seed: def.id,
    color: def.color,
    shape: def.shape,
    state: def.state,
    size: 108,
  });

  const info = document.createElement('div');
  info.className = 'member-info';
  const nameEl = document.createElement('span');
  nameEl.className = 'member-name';
  nameEl.textContent = def.id;
  const metaEl = document.createElement('span');
  metaEl.className = 'member-meta';
  metaEl.textContent = `${def.shape} / ${def.state}`;
  info.append(nameEl, metaEl);
  el.append(info);

  const member = { def, bot, el, metaEl };
  bot.on('state', ({ state }) => {
    metaEl.textContent = `${bot.shape} / ${state}`;
  });

  el.addEventListener('click', () => inspectFleetMember(member));
  el.addEventListener('keydown', (e) => {
    if (e.key === 'Enter' || e.key === ' ') {
      e.preventDefault();
      inspectFleetMember(member);
    }
  });

  others.push(bot);
  fleetCards.push(member);
  $('roster').append(el);
}

$('fleet-sync').addEventListener('click', () => {
  const t = performance.now();
  const targetState = main.target;
  for (const m of fleetCards) {
    m.bot.sync(t, targetState, t);
    m.metaEl.textContent = `${m.bot.shape} / ${m.bot.state}`;
  }
});

$('fleet-poke').addEventListener('click', () => {
  fleetCards.forEach((m, i) => {
    setTimeout(() => {
      const r = m.bot.canvas.getBoundingClientRect();
      m.bot.poke(r.left + r.width * 0.5, r.top + r.height * 0.58);
    }, i * 35);
  });
});

/* ---------- Real-World Contexts: Small Sizes & Chat List ---------- */

for (const size of [16, 20, 24, 32, 48, 64, 96]) {
  const fig = document.createElement('figure');
  small.push(new BoxBot(fig, { size, compact: true, interactive: false, color: 'orange', shape: 'cube' }));
  const cap = document.createElement('figcaption');
  cap.textContent = `${size}px`;
  fig.append(cap);
  $('sizes').append(fig);
}

const CHAT = [
  { id: 'ada', color: 'violet', shape: 'cube', state: 'working', time: 'now', text: 'Running cargo test across all 11 states...' },
  { id: 'milo', color: 'sun', shape: 'soft', state: 'asking', time: '1m', text: 'Which build target should I ship to staging?' },
  { id: 'juno', color: 'sky', shape: 'tall', state: 'talking', time: '3m', text: 'Sent. Two replies came back already.' },
  { id: 'pico', color: 'teal', shape: 'crate', state: 'asleep', time: '03:10', text: 'Nightly backup finished with zero warnings.' },
  { id: 'nova', color: 'pink', shape: 'wide', state: 'stuck', time: '12m', text: 'The OAuth token expired. Need a quick sign-in.' },
];

for (const item of CHAT) {
  const line = document.createElement('div');
  line.className = 'line';
  const av = document.createElement('div');
  small.push(
    new BoxBot(av, {
      name: item.id,
      seed: item.id,
      color: item.color,
      shape: item.shape,
      size: 44,
      compact: true,
      state: item.state,
      interactive: false,
    }),
  );
  const body = document.createElement('div');
  body.className = 'body';
  const topRow = document.createElement('div');
  topRow.className = 'top-row';
  const who = document.createElement('span');
  who.className = 'who';
  who.textContent = item.id;
  const time = document.createElement('span');
  time.className = 'time';
  time.textContent = item.time;
  topRow.append(who, time);
  const what = document.createElement('div');
  what.className = 'what';
  what.textContent = item.text;
  body.append(topRow, what);
  line.append(av, body);
  $('chat').append(line);
}

/* ---------- Deep links for checks ---------- */

const q = new URLSearchParams(location.search);
const validStyleKeys = new Set(BoxBot.STYLE.flatMap((s) => [s.key, s.name]));
const rawColor = q.get('color');
if (rawColor && /^[0-9a-fA-F]{3}(?:[0-9a-fA-F]{3})?$/.test(rawColor)) main.set({ color: `#${rawColor}` });
const rawShape = q.get('shape');
if (rawShape && BoxBot.SHAPES.includes(rawShape)) main.set({ shape: rawShape });
const rawStyle = q.get('style');
if (rawStyle) {
  const safeStyle = Object.create(null);
  for (const part of rawStyle.split(',')) {
    const [k, v] = part.split(':');
    const num = +v;
    if (k && validStyleKeys.has(k) && Number.isFinite(num)) safeStyle[k] = num;
  }
  if (Object.keys(safeStyle).length) main.set({ style: safeStyle });
}
if (q.get('blush')) $('blush').click();
if (q.get('tongue')) $('tongue').click();
if (q.get('hat') === 'turn') $('level').click();
if (q.get('motion') === 'full') $('reduced').click();
const rawState = q.get('state');
if (rawState && BoxBot.STATES.includes(rawState)) {
  [main, ...others].forEach((b) => b.setState(rawState, { immediate: true }));
}
const rawBack = q.get('back');
if (rawBack) {
  for (const btn of document.querySelectorAll('[data-back]')) {
    if (btn.dataset.back === rawBack) {
      btn.click();
      break;
    }
  }
}

paintSwatches();
paintShapes();
show();
renderCode();

window.lab = { main, others, small, syncBots, BoxBot };
