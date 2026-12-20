// Service worker of the study site. `kb build` puts VERSION (a hash of the
// site) and FILES (every file of the site) in front of this code.
//
// - On install every file is stored, so the whole site reads offline.
// - Pages come from the network first, so a new build shows at once; from
//   the store when offline or when the network takes more than WAIT.
// - Other files come from the store first. Only files of the site itself are
//   handled and stored: the site needs nothing from other hosts.
// - A new build has a new VERSION and its own store. The store before it is
//   kept, for pages still open on the old build, and older ones are deleted.

const PREFIX = "kb-";
const CACHE = PREFIX + VERSION;
const ROOT = new URL("./", self.location).href;
const WAIT = 4000;

// Hosts such as Cloudflare Pages answer `page.html` with a redirect to
// `page`; a stored redirect cannot answer a page request, so keep the body.
async function plain(response) {
  if (!response.redirected) return response;
  return new Response(await response.blob(), { status: response.status, statusText: response.statusText, headers: response.headers });
}

// Files fetched at once on install. One by one, a site of a few hundred files
// (most of them answered with a redirect first, see above) took minutes, and a
// tab closed before the end left the site without its offline copy.
const PARALLEL = 8;

self.addEventListener("install", (event) => {
  event.waitUntil(
    caches.open(CACHE).then(async (cache) => {
      let next = 0;
      async function worker() {
        while (next < FILES.length) {
          const url = new URL(FILES[next++], ROOT).href;
          const response = await fetch(url, { cache: "no-cache" });
          if (response.ok) await cache.put(url, await plain(response));
        }
      }
      // A file that cannot be fetched fails the install, as before: the
      // browser tries again on a later visit.
      await Promise.all(Array.from({ length: PARALLEL }, worker));
    }).then(() => self.skipWaiting()),
  );
});

self.addEventListener("activate", (event) => {
  event.waitUntil(
    caches.keys().then((keys) => {
      const ours = keys.filter((key) => key.startsWith(PREFIX) && key !== CACHE);
      const old = ours.slice(0, -1); // keys come oldest first; keep the last build's
      return Promise.all(old.map((key) => caches.delete(key)));
    }).then(() => self.clients.claim()),
  );
});

// A page may be asked for as `x`, `x.html`, `x/` or `x/index.html`. This
// build's store is looked in first, then the last build's (for a page still
// open on it, whose files had other names).
async function stored(request) {
  const url = new URL(request.url);
  url.search = "";
  url.hash = "";
  const base = url.href;
  const names = [base, base + ".html", base.endsWith("/") ? base + "index.html" : base + "/index.html"];
  const cache = await caches.open(CACHE);
  for (const name of names) {
    const hit = await cache.match(name);
    if (hit) return hit;
  }
  for (const name of names) {
    const hit = await caches.match(name);
    if (hit) return hit;
  }
  return undefined;
}

async function page(request) {
  const network = fetch(request);
  const first = await Promise.race([
    network.then((response) => ({ response }), () => ({ failed: true })),
    new Promise((resolve) => setTimeout(() => resolve({ late: true }), WAIT)),
  ]);
  if (first.response) return first.response;
  const hit = await stored(request);
  if (hit) return hit;
  if (first.late) {
    try {
      return await network;
    } catch {
      // offline after all
    }
  }
  // Not a page of the site. mdBook's 404 page works at any depth.
  return (await caches.match(ROOT + "404.html")) || Response.error();
}

async function file(request) {
  const hit = await stored(request);
  if (hit) return hit;
  const response = await fetch(request);
  if (response.status === 200 && response.type === "basic") {
    try {
      const cache = await caches.open(CACHE);
      await cache.put(request, response.clone());
    } catch {
      // not storable; it is still shown
    }
  }
  return response;
}

self.addEventListener("fetch", (event) => {
  const request = event.request;
  if (request.method !== "GET" || !request.url.startsWith(ROOT)) return;
  event.respondWith(request.mode === "navigate" ? page(request) : file(request));
});
