// Network first, so new builds show up at once; falls back to the cache offline.
const C = 'lanternkin-1';
const FILES = ['./', 'index.html', 'shell.js', 'lanternkin.wasm', 'manifest.webmanifest', 'icon-192.png', 'icon-512.png'];
self.addEventListener('install', e => e.waitUntil(caches.open(C).then(c => c.addAll(FILES)).then(() => self.skipWaiting())));
self.addEventListener('activate', e => e.waitUntil(self.clients.claim()));
self.addEventListener('fetch', e => {
  // The update check must never be answered from the cache.
  if (e.request.method !== 'GET' || e.request.url.endsWith('/version.txt')) return;
  // Ask the server whether each file changed, rather than trusting the browser's own copy.
  const fresh = e.request.mode === 'navigate' ? fetch(e.request) : fetch(e.request, { cache: 'no-cache' });
  e.respondWith(fresh.then(r => { if (r.ok) { const k = r.clone(); caches.open(C).then(c => c.put(e.request, k)); } return r; }).catch(() => caches.match(e.request, { ignoreSearch: true })));
});
