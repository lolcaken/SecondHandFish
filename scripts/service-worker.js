// scripts/precache.py prepends the content digests and revision.
const base = self.registration.scope;
const prefix = "secondhandfish:" + base + ":";
const name = prefix + revision;
const assets = new Map(
  Object.entries(files).map(([path, digest]) => [
    new URL(path, base).href,
    digest,
  ]),
);
const home = new URL("index.html", base).href;

async function save(cache, url) {
  // Never combine stale Pages responses with a different engine build.
  const response = await fetch(url + "?build=" + revision, {
    cache: "no-store",
  });
  if (!response.ok) throw new Error("Unavailable asset " + url);
  const data = await response.clone().arrayBuffer();
  const hash = new Uint8Array(await crypto.subtle.digest("SHA-256", data));
  const hex = Array.from(hash, (n) => n.toString(16).padStart(2, "0")).join("");
  if (hex !== assets.get(url)) throw new Error("Inconsistent build for " + url);
  await cache.put(url, response);
}

async function ensureSaved() {
  const cache = await caches.open(name);
  const stored = new Set((await cache.keys()).map((r) => r.url));
  const missing = Array.from(assets.keys()).filter((url) => !stored.has(url));
  await Promise.all(missing.map((url) => save(cache, url)));
}

self.addEventListener("install", (event) => {
  event.waitUntil(ensureSaved());
});

// Let existing tabs finish on the old build before retiring its resources.
self.addEventListener("activate", (event) => {
  event.waitUntil(
    (async () => {
      for (const key of await caches.keys()) {
        if (key.startsWith(prefix) && key !== name) await caches.delete(key);
      }
      await self.clients.claim();
    })(),
  );
});

self.addEventListener("message", (event) => {
  if (event.data !== "check-offline" || !event.ports[0]) return;
  const reply = (ready) => event.ports[0].postMessage(ready);
  event.waitUntil(
    ensureSaved().then(
      () => reply(true),
      () => reply(false),
    ),
  );
});

self.addEventListener("fetch", (event) => {
  const request = event.request;
  if (request.method !== "GET") return;
  const url = new URL(request.url);
  url.search = "";
  url.hash = "";
  // Challenge parameters and position fragments stay in the page's URL.
  const key = url.href === base ? home : url.href;
  if (!assets.has(key)) return;
  event.respondWith(
    (async () => {
      const cache = await caches.open(name);
      return (await cache.match(key, { ignoreVary: true })) || fetch(request);
    })(),
  );
});
