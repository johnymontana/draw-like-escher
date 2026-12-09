// build.mjs supplies a digest of this worker and every public course file.
const version = '__STUDIO_VERSION__';
const prefix = 'drawing-studio-course-';
const cacheName = prefix + version;
const completed = '/__studio_offline_complete__';
let manifestPromise, download;

async function manifest() {
  if (!manifestPromise)
    manifestPromise = (async () => {
      const cache = await caches.open(cacheName);
      const existing = await cache.match('/offline.json');
      if (existing) return existing.json();
      const reply = await fetch('/offline.json', { cache: 'reload' });
      if (!reply.ok) throw Error('The course manifest is unavailable.');
      const info = await reply.clone().json();
      if (info.version !== version)
        throw Error('The course has been updated. Reload to download the current edition.');
      await cache.put('/offline.json', reply);
      return info;
    })().catch((error) => {
      manifestPromise = null;
      throw error;
    });
  return manifestPromise;
}

async function fetchAsset(cache, entry, requireCached = true) {
  const current = await cache.match(entry.url);
  if (current) return current;
  const reply = await fetch(entry.url, { cache: 'reload' });
  if (!reply.ok || reply.type === 'opaque') throw Error('Could not download ' + entry.url);
  const bytes = await reply.clone().arrayBuffer();
  const hash = Array.from(new Uint8Array(await crypto.subtle.digest('SHA-256', bytes)), (v) =>
    v.toString(16).padStart(2, '0')
  ).join('');
  if (hash !== entry.hash)
    throw Error('Course file changed during download. Reopen the studio to get the new edition.');
  try {
    await cache.put(entry.url, reply.clone());
  } catch (error) {
    // Online reads can use measured bytes even when temporary cache space is full.
    // Installing or downloading an edition must retain every promised asset.
    if (requireCached) throw error;
  }
  return reply;
}

async function collect(all) {
  const cache = await caches.open(cacheName);
  const info = await manifest();
  const items = all ? info.assets : info.assets.filter((item) =>
    !item.url.startsWith('/content/') && !item.url.startsWith('/relate/')
  );
  let index = 0,
    done = 0;
  const send = async (message) => {
    for (const client of await self.clients.matchAll({ includeUncontrolled: true, type: 'window' }))
      client.postMessage(message);
  };
  async function load() {
    while (index < items.length) {
      const entry = items[index++];
      await fetchAsset(cache, entry);
      done++;
      if (all && (done % 25 === 0 || done === items.length))
        await send({ type: 'course-progress', done, total: items.length });
    }
  }
  await Promise.all(Array.from({ length: 4 }, load));
  if (all) await cache.put(completed, new Response(version));
  return { complete: all, version };
}

self.addEventListener('install', (event) => {
  event.waitUntil(
    (async () => {
      // A learner who chose the whole course keeps an offline course across updates.
      const old = (await caches.keys()).filter(
        (name) => name.startsWith(prefix) && name !== cacheName
      );
      const previous = await Promise.all(
        old.map(async (key) => (await caches.open(key)).match(completed))
      );
      await collect(previous.some(Boolean));
    })()
  );
});
self.addEventListener('activate', (event) => {
  event.waitUntil(
    (async () => {
      for (const name of await caches.keys())
        if (name.startsWith(prefix) && name !== cacheName) await caches.delete(name);
      await self.clients.claim();
    })()
  );
});
self.addEventListener('message', (event) => {
  const port = event.ports[0];
  if (!port) return;
  event.waitUntil(
    (async () => {
      try {
        if (event.data === 'download-course') {
          if (!download)
            download = collect(true).finally(() => {
              download = null;
            });
          port.postMessage(await download);
        } else if (event.data === 'course-status') {
          const ready = await (await caches.open(cacheName)).match(completed);
          const info = await manifest();
          port.postMessage({
            complete: Boolean(ready),
            version,
            bytes: info.assets.reduce((total, entry) => total + entry.size, 0),
          });
        }
      } catch (error) {
        port.postMessage({ error: error.message });
      }
    })()
  );
});
self.addEventListener('fetch', (event) => {
  const request = event.request,
    url = new URL(request.url);
  if (request.method !== 'GET' || url.origin !== self.location.origin) return;
  const room =
    /^\/(?:$|(?:desk|lesson|catalog|pinup|techniques|help|warmup|sketchbook|bench)(?:\/|$))/.test(
      url.pathname
    );
  event.respondWith(
    (async () => {
      const cache = await caches.open(cacheName);
      const file = request.mode === 'navigate' && room ? '/index.html' : url.pathname;
      const hit = await cache.match(file);
      if (hit) return hit;
      const info = await manifest();
      const asset = info.assets.find((entry) => entry.url === file);
      if (asset) return fetchAsset(cache, asset, false);
      return fetch(request);
    })().catch(
      () =>
        new Response(
          'This file is unavailable offline. Open Studio menu and download the course while connected.',
          { status: 503, headers: { 'Content-Type': 'text/plain' } }
        )
    )
  );
});
