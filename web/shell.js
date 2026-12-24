'use strict';
const KEY = 'lanternkin.save';
const BUILD = '@BUILD@'; // filled in by build-web.sh
const $ = s => document.querySelector(s);
document.documentElement.dataset.build = BUILD;
const BTN = { u: 1, d: 2, l: 4, r: 8, A: 16, B: 32, S: 64 };
const RATE = 32000;
const dlg = $('#dlg');
let keys = 0, touch = 0, wasm, actx, nextT = 0;

const store = {
  get() { try { return localStorage.getItem(KEY) || ''; } catch { return ''; } },
  set(v) { try { localStorage.setItem(KEY, v); return true; } catch { $('#msg').textContent = 'Could not save: browser storage is unavailable.'; return false; } },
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

// --- touch: every active finger is re-evaluated, so thumbs can slide between directions
function readTouches(e) {
  if (dlg.open || e.target.closest('.settings')) return; // ordinary buttons: let the browser click them
  e.preventDefault();
  wake();
  let m = joy ? readStick([...e.touches].filter(t => t.target.closest('#l') && !t.target.closest('.settings'))) : 0;
  const pad = $('#pad').getBoundingClientRect();
  for (const t of e.touches) {
    const x = t.clientX, y = t.clientY;
    if (t.target.closest('.settings')) continue;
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

const MAP = { ArrowUp: 1, KeyW: 1, ArrowDown: 2, KeyS: 2, ArrowLeft: 4, KeyA: 4, ArrowRight: 8, KeyD: 8, KeyZ: 16, Space: 16, KeyJ: 16, KeyX: 32, KeyK: 32, ShiftLeft: 32, Backspace: 32, Enter: 64, Escape: 64 };
addEventListener('keydown', e => { if (!dlg.open && MAP[e.code]) { keys |= MAP[e.code]; wake(); e.preventDefault(); } });
addEventListener('keyup', e => { if (MAP[e.code]) keys &= ~MAP[e.code]; });
addEventListener('blur', () => { keys = touch = 0; stick = null; drawStick(0, 0); });
$('#mode').addEventListener('click', () => setMode(!joy, true));
{ let m = ''; try { m = localStorage.getItem(MODE); } catch {} setMode(m === 'joystick', false); }

// --- settings and save files: the game pauses while this panel is open
let incoming = '';
function sum(s) {
  const row = k => (s.match(new RegExp('^' + k + ' (.*)$', 'm')) || [])[1] || '';
  return `${[...row('friend')].filter(c => c === '1').length} kin befriended, ${(+row('coins') || 0).toLocaleString()} coins`;
}
function panel(note) {
  const s = store.get();
  $('#main').hidden = false; $('#ask').hidden = $('#risk').hidden = true;
  $('#have').textContent = s ? `Last saved: ${sum(s)}. To save where you are right now, use Save in the game menu first.` : 'Nothing is saved on this device yet.';
  $('#export').disabled = !s;
  $('#import').disabled = !wasm;
  $('#note').textContent = note || '';
  if (!dlg.open) { keys = touch = 0; stick = null; drawStick(0, 0); dlg.showModal(); }
}
for (const b of document.querySelectorAll('.settings')) b.addEventListener('click', () => panel());
dlg.addEventListener('close', () => { keys = touch = 0; incoming = ''; if (document.activeElement) document.activeElement.blur(); });
$('#close').addEventListener('click', () => dlg.close());
$('#no').addEventListener('click', () => panel('Nothing was changed.'));
$('#export').addEventListener('click', () => {
  const d = new Date(), p = n => String(n).padStart(2, '0');
  const a = document.createElement('a');
  a.href = URL.createObjectURL(new Blob([store.get()], { type: 'text/plain' }));
  a.download = `lanternkin-${d.getFullYear()}-${p(d.getMonth() + 1)}-${p(d.getDate())}-${p(d.getHours())}${p(d.getMinutes())}.txt`;
  document.body.append(a); a.click(); a.remove();
  setTimeout(() => URL.revokeObjectURL(a.href), 60000);
  $('#note').textContent = `Exported as ${a.download}`;
});
$('#import').addEventListener('click', () => { $('#pick').value = ''; $('#pick').click(); });
$('#pick').addEventListener('change', async () => {
  const f = $('#pick').files[0];
  if (!f) return;
  try {
    const text = f.size < 2e6 ? await f.text() : '', b = new TextEncoder().encode(text);
    view(Uint8Array, wasm.text_buf(b.length), b.length).set(b);
    // The game's own loader decides, so a bad file never touches the current save.
    if (!wasm.check_save()) return panel(`${f.name} is not a Lanternkin save, or it is damaged. Nothing was changed.`);
    incoming = text;
  } catch { return panel('That file could not be read. Nothing was changed.'); }
  const s = store.get();
  $('#cmp').textContent = `${f.name}: ${sum(incoming)}. ` + (s ? `It replaces the save on this device: ${sum(s)}. Export that one first if you want to keep it.` : 'There is no save on this device to lose.');
  $('#main').hidden = true; $('#ask').hidden = false;
});
$('#yes').addEventListener('click', () => {
  if (incoming && store.set(incoming)) location.reload();
  else panel('This browser would not store the save. Nothing was changed.');
});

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
function keepSave() {
  const n = wasm.save_len();
  return !n || store.set(new TextDecoder().decode(view(Uint8Array, wasm.save_ptr(), n)));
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
  $('#main').hidden = $('#ask').hidden = true; $('#risk').hidden = false;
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
    const b = i => g.buttons[i] && g.buttons[i].pressed;
    if (b(12) || g.axes[1] < -0.5) m |= 1;
    if (b(13) || g.axes[1] > 0.5) m |= 2;
    if (b(14) || g.axes[0] < -0.5) m |= 4;
    if (b(15) || g.axes[0] > 0.5) m |= 8;
    if (b(0)) m |= 16;
    if (b(1)) m |= 32;
    if (b(9)) m |= 64;
  }
  return m;
}

// Any call into the game may grow its memory, which detaches the old buffer.
// Taking the pointer as an argument means the call has finished before `buffer` is read.
const view = (T, ptr, n) => new T(wasm.memory.buffer, ptr, n);

// --- audio: queue short buffers a little ahead of the clock
function wake() {
  if (!actx) {
    try { if (navigator.audioSession) navigator.audioSession.type = 'playback'; } catch {}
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
  const save = new TextEncoder().encode(store.get());
  view(Uint8Array, wasm.text_buf(save.length), save.length).set(save);
  wasm.init(Date.now() >>> 0);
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
    // The small tolerance keeps 60 Hz screens at exactly one tick per frame.
    while (acc >= STEP - 1) { wasm.tick(keys | touch | pads()); acc = Math.max(0, acc - STEP); ran = true; }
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
