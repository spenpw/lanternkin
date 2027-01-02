'use strict';
const KEY = 'lanternkin.save';
const BUILD = '30bbb502056c'; // filled in by build-web.sh
const $ = s => document.querySelector(s);
document.documentElement.dataset.build = BUILD;
const BTN = { u: 1, d: 2, l: 4, r: 8, A: 16, B: 32, S: 64 };
const RATE = 32000;
const dlg = $('#dlg');
let typed = false, keys = 0, touch = 0, wasm, actx, nextT = 0;

// A save that won't load moves to one of these keys before anything is written over it. They are only ever added to.
const OLD = KEY + '.old';
const oldKey = n => OLD + (n ? '.' + (n + 1) : '');
const why = e => e && e.name === 'QuotaExceededError' ? 'Browser storage is full.' : 'This browser is blocking storage.';
let bad = ''; // the stored save, if it won't load and has no copy yet
let unsaved = ''; // newer than what's stored, because the last save failed
const store = {
  // Throws if the browser blocks storage.
  read() { return localStorage.getItem(KEY) || ''; },
  get() { try { return store.read(); } catch { return ''; } },
  put(k, v) { localStorage.setItem(k, v); if (localStorage.getItem(k) !== v) throw new Error('not stored'); },
  // Returns why it failed, or nothing.
  set(v) {
    try {
      if (bad) store.keep();
      store.put(KEY, v);
      unsaved = '';
      return '';
    } catch (e) { failed = e; return why(e); }
  },
  olds() {
    const out = [];
    try { for (let t; (t = localStorage.getItem(oldKey(out.length))) !== null;) out.push(t); } catch {}
    return out;
  },
  keep() {
    const o = store.olds();
    if (!o.includes(bad)) store.put(oldKey(o.length), bad);
    bad = '';
  },
};

// --- movement style: D-pad or floating joystick, remembered on this device
const MODE = 'lanternkin.controls';
const DEAD = 14, REACH = 46;
let joy = false, stick = null;
function setMode(on, save) {
  joy = on; stick = null; touch = 0;
  $('#l').classList.toggle('joy', on);
  $('#mode').textContent = on ? 'Switch to D-pad' : 'Switch to joystick';
  drawStick(0, 0);
  if (save) try { localStorage.setItem(MODE, on ? 'joystick' : 'dpad'); } catch {}
}
function drawStick(dx, dy) {
  const el = $('#stick');
  el.style.left = stick ? stick.x + 'px' : '';
  el.style.top = stick ? stick.y + 'px' : '';
  el.classList.toggle('on', !!(stick && stick.dir));
  $('#knob').style.transform = `translate(${dx}px,${dy}px)`;
}
function readStick(touches) {
  const box = $('#l').getBoundingClientRect();
  let t = stick && touches.find(q => q.identifier === stick.id);
  if (!t) {
    t = touches[0];
    stick = t ? { id: t.identifier, x: t.clientX - box.left, y: t.clientY - box.top, dir: 0 } : null;
  }
  if (!t) { drawStick(0, 0); return 0; }
  let dx = t.clientX - box.left - stick.x, dy = t.clientY - box.top - stick.y;
  const d = Math.hypot(dx, dy);
  if (d > REACH) {
    // The base trails the thumb, so reversing direction is always a short move.
    const k = 1 - REACH / d;
    stick.x += dx * k; stick.y += dy * k; dx *= 1 - k; dy *= 1 - k;
  }
  if (d < DEAD) stick.dir = 0;
  else {
    // Favour the current axis so a near-diagonal push doesn't jitter.
    const bias = stick.dir & 12 ? 1.35 : stick.dir & 3 ? 1 / 1.35 : 1;
    stick.dir = Math.abs(dx) * bias > Math.abs(dy) ? (dx > 0 ? BTN.r : BTN.l) : (dy > 0 ? BTN.d : BTN.u);
  }
  drawStick(dx, dy);
  return stick.dir;
}

// --- sound: off means none of the device's audio is held, so another app's music can play. Remembered on this device
const SOUND = 'lanternkin.sound';
let quiet = false;
function setSound(on, save) {
  quiet = !on;
  $('#opts .sound').setAttribute('aria-pressed', on);
  $('#sound').textContent = on ? 'Turn sound off' : 'Turn sound on';
  if (save) try { localStorage.setItem(SOUND, on ? 'on' : 'off'); } catch {}
  if (on) { if (save) wake(); return; } // a browser only starts sound at a press
  if (actx) actx.close().catch(() => {});
  actx = null; nextT = 0;
  session('ambient');
}

// --- touch: every active finger is re-evaluated, so thumbs can slide between directions
function readTouches(e) {
  if (dlg.open || e.target.closest('#opts button, .settings')) return; // ordinary buttons: let the browser click them
  e.preventDefault();
  wake();
  let m = joy ? readStick([...e.touches].filter(t => t.target.closest('#l') && !t.target.closest('#opts button'))) : 0;
  const pad = $('#pad').getBoundingClientRect();
  for (const t of e.touches) {
    const x = t.clientX, y = t.clientY;
    if (t.target.closest('#opts button, .settings')) continue;
    if (t.target.closest('#l')) {
      if (joy) continue;
      const dx = x - (pad.left + pad.width / 2), dy = y - (pad.top + pad.height / 2);
      if (Math.hypot(dx, dy) > pad.width * 0.1) m |= Math.abs(dx) > Math.abs(dy) ? (dx > 0 ? BTN.r : BTN.l) : (dy > 0 ? BTN.d : BTN.u);
    } else if (t.target.closest('#r')) {
      let best = null, bd = 1e9;
      for (const id of ['A', 'B', 'S']) {
        const r = $('#' + id).getBoundingClientRect();
        const d = Math.hypot(x - (r.left + r.width / 2), y - (r.top + r.height / 2));
        if (d < bd) { bd = d; best = id; }
      }
      if (bd < 90) m |= BTN[best];
    } else if (t.target.closest('canvas')) m |= BTN.A;
  }
  touch = m;
  for (const [sel, b] of [['.u', 1], ['.d', 2], ['.le', 4], ['.ri', 8], ['#A', 16], ['#B', 32], ['#S', 64]]) $(sel).classList.toggle('on', !!(m & b));
}
for (const n of ['touchstart', 'touchmove', 'touchend', 'touchcancel']) document.addEventListener(n, readTouches, { passive: false });
for (const n of ['gesturestart', 'contextmenu', 'dblclick']) document.addEventListener(n, e => e.preventDefault());

// The real bindings, with the names shown under Settings. Input and that list both read these.
const KEYS = [
  ['ArrowUp', 1, 'Arrow keys'], ['ArrowDown', 2, 'Arrow keys'], ['ArrowLeft', 4, 'Arrow keys'], ['ArrowRight', 8, 'Arrow keys'],
  ['KeyW', 1, 'WASD'], ['KeyS', 2, 'WASD'], ['KeyA', 4, 'WASD'], ['KeyD', 8, 'WASD'],
  ['Space', 16, 'Space'], ['KeyZ', 16, 'Z'], ['KeyJ', 16, 'J'],
  ['KeyX', 32, 'X'], ['KeyK', 32, 'K'], ['ShiftLeft', 32, 'Left Shift'], ['Backspace', 32, 'Backspace'],
  ['Enter', 64, 'Enter'], ['Escape', 64, 'Esc'],
];
const PADS = [[12, 1, 'D-pad'], [13, 2, 'D-pad'], [14, 4, 'D-pad'], [15, 8, 'D-pad'], [0, 16, 'A (or Cross)'], [1, 32, 'B (or Circle)'], [9, 64, 'Start']];
const STICK = [[1, -1, 1], [1, 1, 2], [0, -1, 4], [0, 1, 8]]; // axis, direction, button
const MAP = Object.fromEntries(KEYS);
addEventListener('keydown', e => { typed = true; if (!dlg.open && MAP[e.code]) { keys |= MAP[e.code]; wake(); e.preventDefault(); } });
addEventListener('keyup', e => { if (MAP[e.code]) keys &= ~MAP[e.code]; });
addEventListener('blur', () => { keys = touch = 0; stick = null; drawStick(0, 0); });
$('#mode').addEventListener('click', () => setMode(!joy, true));
for (const b of document.querySelectorAll('.sound')) b.addEventListener('click', () => setSound(quiet, true));
{ let m = ''; try { m = localStorage.getItem(MODE); } catch {} setMode(m === 'joystick', false); }
{ let m = ''; try { m = localStorage.getItem(SOUND); } catch {} setSound(m !== 'off', false); }

// --- settings and save files: the game pauses while this panel is open
let incoming = '';
function sum(s) {
  const row = k => (s.match(new RegExp('^' + k + ' (.*)$', 'm')) || [])[1] || '';
  return `${[...row('friend')].filter(c => c === '1').length} kin befriended, ${(+row('coins') || 0).toLocaleString()} coins`;
}
const page = id => { for (const p of ['main', 'ask', 'risk', 'keys']) $('#' + p).hidden = p !== id; };
let failed = null, nth = 0;
function panel(note) {
  const s = store.get();
  page('main');
  $('#have').textContent = unsaved ? `The last save failed. ${why(failed)} Export your progress to keep it.` : s ? `Last saved: ${sum(s)}. To save where you are right now, use Save in the game menu first.` : 'Nothing is saved on this device yet.';
  $('#export').disabled = !s && !unsaved;
  const o = store.olds().length;
  $('#oldsave').hidden = !o && !bad;
  $('#oldsave').textContent = o > 1 ? `Export unreadable save ${nth % o + 1} of ${o}` : 'Export unreadable save';
  devices();
  $('#import').disabled = !wasm;
  $('#note').textContent = note || '';
  if (!dlg.open) { keys = touch = 0; stick = null; drawStick(0, 0); dlg.showModal(); }
}
for (const b of document.querySelectorAll('.settings')) b.addEventListener('click', () => panel());
dlg.addEventListener('close', () => { keys = touch = 0; incoming = ''; if (document.activeElement) document.activeElement.blur(); });
$('#close').addEventListener('click', () => dlg.close());
$('#no').addEventListener('click', () => panel('Nothing was changed.'));
function download(text, name) {
  const d = new Date(), p = n => String(n).padStart(2, '0');
  const a = document.createElement('a');
  a.href = URL.createObjectURL(new Blob([text], { type: 'text/plain' }));
  a.download = `${name}-${d.getFullYear()}-${p(d.getMonth() + 1)}-${p(d.getDate())}-${p(d.getHours())}${p(d.getMinutes())}.txt`;
  document.body.append(a); a.click(); a.remove();
  setTimeout(() => URL.revokeObjectURL(a.href), 60000);
  return `Exported as ${a.download}`;
}
$('#export').addEventListener('click', () => { $('#note').textContent = download(unsaved || store.get(), 'lanternkin'); });
$('#oldsave').addEventListener('click', () => {
  const o = store.olds();
  const say = download(o.length ? o[nth++ % o.length] : bad, 'lanternkin-unreadable');
  panel(say);
});
$('#import').addEventListener('click', () => { $('#pick').value = ''; $('#pick').click(); });
$('#pick').addEventListener('change', async () => {
  const f = $('#pick').files[0];
  if (!f) return;
  try {
    const text = f.size < 2e6 ? await f.text() : '';
    tell(text);
    // The game's own loader decides, so a bad file never touches the current save.
    if (!wasm.check_save()) return panel(`${f.name} is not a Lanternkin save, or it is damaged. Nothing was changed.`);
    incoming = text;
  } catch { return panel('That file could not be read. Nothing was changed.'); }
  const s = store.get();
  $('#cmp').textContent = `${f.name}: ${sum(incoming)}. ` + (s ? `It replaces the save on this device: ${sum(s)}. Export that one first if you want to keep it.` : 'There is no save on this device to lose.');
  page('ask');
});
$('#yes').addEventListener('click', () => {
  const no = store.set(incoming);
  if (no) panel(`${no} Nothing was changed.`); else location.reload();
});

// --- the controls list, for whatever this device has besides touch buttons, which are labelled already
const USES = [[15, 'Move'], [16, 'A: talk, choose'], [32, 'B: back, hold to run'], [64, 'Menu']];
const anyPad = () => [...(navigator.getGamepads ? navigator.getGamepads() : [])].some(Boolean);
function devices() {
  const show = [];
  if (typed || matchMedia('(hover:hover) and (pointer:fine)').matches) show.push(['Keyboard', KEYS, []]);
  if (anyPad()) show.push(['Gamepad', PADS, ['left stick']]);
  $('#controls').hidden = !show.length;
  $('#lists').replaceChildren(...show.map(([head, table, stick]) => {
    const box = document.createElement('dl'), add = (tag, text) => { const e = document.createElement(tag); e.textContent = text; box.append(e); };
    add('h3', head);
    for (const [bits, what] of USES) {
      const names = [...new Set(table.filter(r => r[1] & bits).map(r => r[2])), ...(bits === 15 ? stick : [])];
      const last = names.pop();
      add('dt', what); add('dd', names.length ? names.join(', ') + ' or ' + last : last);
    }
    return box;
  }));
}
$('#controls').addEventListener('click', () => { page('keys'); $('#back').focus(); });
$('#back').addEventListener('click', () => panel());
for (const n of ['gamepadconnected', 'gamepaddisconnected']) addEventListener(n, devices);

// --- updates: compare this build with the one on the server
let ready = false, busy = false;
function label() {
  for (const b of document.querySelectorAll('.settings')) { b.textContent = ready ? 'Update ready' : 'Settings'; b.classList.toggle('ready', ready); }
  $('#update').textContent = busy ? 'Checking...' : ready ? 'Update now' : 'Check for updates';
  $('#update').classList.toggle('go', ready);
  $('#close').classList.toggle('go', !ready);
}
async function check() {
  const r = await fetch('version.txt', { cache: 'no-store', signal: AbortSignal.timeout(8000) });
  if (!r.ok) throw new Error('no version');
  ready = (await r.text()).trim() !== BUILD;
}
// Stores a pending save and tells the game how it went. False if it could not be stored.
function keepSave() {
  const n = wasm.save_len();
  if (!n) return !unsaved;
  const text = new TextDecoder().decode(view(Uint8Array, wasm.save_ptr(), n)), no = store.set(text);
  if (no) unsaved = text;
  tell(no && no + ' You can export your progress under Settings.');
  wasm.save_done();
  return !no;
}
$('#update').addEventListener('click', async () => {
  if (busy) return;
  busy = true;
  $('#note').textContent = '';
  label();
  let say = 'You have the newest version.';
  try { await check(); } catch { say = "Can't reach the server to check. Try again when you're connected."; ready = false; }
  busy = false;
  label();
  if (!dlg.open) return; // closed while checking: don't interrupt the game
  if (!ready) { $('#note').textContent = say; return; }
  if (!wasm || (wasm.save_now() && keepSave())) return refresh();
  $('#lose').textContent = unsaved ? "This browser isn't storing your save, so updating loses what you've done since the last one that worked. To keep it, export your save first."
    : "The game can't save at this exact moment, so you'd go back to your last save. To keep everything, finish what you're doing and then update.";
  page('risk');
});
$('#wait').addEventListener('click', () => dlg.close());
$('#force').addEventListener('click', refresh);
// Hosts such as GitHub Pages let browsers reuse files for a while, so fetch fresh copies before reloading.
async function refresh() {
  await Promise.allSettled(['./', 'shell.js', 'lanternkin.wasm'].map(f => fetch(f, { cache: 'reload' }).then(r => r.arrayBuffer())));
  location.reload();
}
const peek = () => { if (!document.hidden && !busy) check().then(label, () => {}); };
document.addEventListener('visibilitychange', peek);
setInterval(peek, 5 * 60000);
peek();

function pads() {
  let m = 0;
  for (const g of navigator.getGamepads ? navigator.getGamepads() : []) {
    if (!g) continue;
    for (const [i, bit] of PADS) if (g.buttons[i] && g.buttons[i].pressed) m |= bit;
    for (const [a, dir, bit] of STICK) if (g.axes[a] * dir > 0.5) m |= bit;
  }
  return m;
}

// Any call into the game may grow its memory, which detaches the old buffer.
// Taking the pointer as an argument means the call has finished before `buffer` is read.
const view = (T, ptr, n) => new T(wasm.memory.buffer, ptr, n);
// Leaves text for the next call into the game.
const tell = s => { const b = new TextEncoder().encode(s); view(Uint8Array, wasm.text_buf(b.length), b.length).set(b); };

// --- audio: queue short buffers a little ahead of the clock
// On iOS, 'playback' silences other apps and ignores the mute switch. 'ambient' leaves them alone.
function session(type) {
  try { if (navigator.audioSession) navigator.audioSession.type = type; } catch {}
}
function wake() {
  if (quiet) return;
  if (!actx) {
    session('playback');
    const C = window.AudioContext || window.webkitAudioContext;
    if (!C) return;
    actx = new C({ sampleRate: RATE });
  }
  if (actx.state !== 'running') actx.resume();
}
function pump() {
  if (!actx || actx.state !== 'running' || document.hidden) return;
  if (nextT < actx.currentTime) nextT = actx.currentTime + 0.03;
  while (nextT < actx.currentTime + 0.10) {
    const n = 1024, src = view(Int16Array, wasm.audio(n), n);
    const buf = actx.createBuffer(1, n, RATE), out = buf.getChannelData(0);
    for (let i = 0; i < n; i++) out[i] = src[i] / 32768;
    const s = actx.createBufferSource();
    s.buffer = buf; s.connect(actx.destination); s.start(nextT);
    nextT += n / RATE;
  }
}
document.addEventListener('visibilitychange', () => { if (actx) document.hidden ? actx.suspend() : actx.resume(); });

(async () => {
  const bytes = await (await fetch('lanternkin.wasm')).arrayBuffer();
  wasm = (await WebAssembly.instantiate(bytes, {})).instance.exports;
  let save = '', say = '';
  try { save = store.read(); } catch (e) { say = why(e) + ' Your progress can only be kept by exporting it under Settings.'; }
  tell(save);
  if (save && !wasm.check_save()) {
    bad = save;
    try { store.keep(); } catch {} // tried again before anything is written
    say = 'Your save could not be loaded. It may be damaged, or from a newer version. A copy is kept: you can export it under Settings.';
  }
  tell(save);
  wasm.init(Date.now() >>> 0);
  if (say) { tell(say); wasm.notice(); }
  // Draw at the game's own size, enlarge by a whole number, then let the browser shrink that to fit.
  // Pixels stay crisp and even at any screen size.
  const PW = 640, PH = 480, canvas = $('#c'), ctx = canvas.getContext('2d', { alpha: false });
  const raw = document.createElement('canvas');
  raw.width = PW; raw.height = PH;
  const rawCtx = raw.getContext('2d', { alpha: false });
  const fit = () => {
    const k = Math.min(4, Math.max(1, Math.ceil(canvas.clientWidth * (devicePixelRatio || 1) / PW - 0.02)));
    if (canvas.width !== PW * k) { canvas.width = PW * k; canvas.height = PH * k; }
  };
  fit();
  addEventListener('resize', fit);
  let last = performance.now(), acc = 0;
  const STEP = 1000 / 60;
  const loop = now => {
    requestAnimationFrame(loop);
    if (dlg.open) { last = now; return; }
    acc += Math.min(now - last, 100);
    last = now;
    let ran = false;
    // With the sound off it's still made, and thrown away. Otherwise it would all pile up for when it's back on.
    // The small tolerance keeps 60 Hz screens at exactly one tick per frame.
    while (acc >= STEP - 1) { wasm.tick(keys | touch | pads()); if (quiet) wasm.audio(Math.round(RATE / 60)); acc = Math.max(0, acc - STEP); ran = true; }
    if (ran) {
      rawCtx.putImageData(new ImageData(view(Uint8ClampedArray, wasm.frame(), PW * PH * 4), PW, PH), 0, 0);
      ctx.imageSmoothingEnabled = false;
      ctx.drawImage(raw, 0, 0, canvas.width, canvas.height);
      keepSave();
    }
    pump();
  };
  requestAnimationFrame(loop);
})().catch(e => { $('#msg').textContent = 'Could not start: ' + e.message; });

if ('serviceWorker' in navigator && isSecureContext) navigator.serviceWorker.register('sw.js');
