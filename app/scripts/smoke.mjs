// Checks the built site (`pnpm build`) through the local Vercel output preview: each route answers
// with the expected status, and every HTML page carries its title, description, canonical URL,
// social card, and structured data. Without API_URL the live routes must fail closed.
import { spawn } from 'node:child_process';
import { setTimeout as sleep } from 'node:timers/promises';

const port = 4399;
const origin = `http://localhost:${port}`;
const server = spawn(process.execPath, ['scripts/preview.mjs'], {
  env: { ...process.env, PORT: String(port), API_URL: '' },
  stdio: ['ignore', 'pipe', 'inherit'],
});

const routes = [
  { path: '/', status: 200, html: true },
  { path: '/certificates', status: 200, html: true },
  { path: '/projects/papers', status: 200, html: true },
  { path: '/projects/vcap', status: 200, html: true },
  { path: '/projects/kargo', status: 200, html: true },
  { path: '/devjourney', status: 503 },
  { path: '/devjourney?path=Python', status: 307, location: '/devjourney/Python' },
  { path: '/api/live', status: 503, type: 'application/json' },
  { path: '/llms.txt', status: 200, type: 'text/plain' },
  { path: '/robots.txt', status: 200, type: 'text/plain' },
  { path: '/sitemap.xml', status: 200, type: 'application/xml' },
  { path: '/manifest.webmanifest', status: 200, type: 'application/manifest+json' },
  { path: '/opengraph-image.png', status: 200, type: 'image/png' },
  { path: '/projects/papers/opengraph-image.png', status: 200, type: 'image/png' },
  { path: '/Upayan_Mazumder_Resume.pdf', status: 200, type: 'application/pdf' },
  { path: '/p', status: 308, location: '/#projects' },
  { path: '/p/old-project', status: 308, location: '/#projects' },
  { path: '/contact', status: 308, location: '/#contact' },
  { path: '/certificates/', status: 308, location: '/certificates' },
  { path: '/does-not-exist', status: 404 },
];

const HEAD_TAGS = [
  /<title>[^<]+<\/title>/,
  /<meta name="description" content="[^"]+"/,
  /<link rel="canonical" href="https:\/\/upayan\.dev[^"]*"/,
  /<meta property="og:image" content="https:\/\/upayan\.dev\/[^"]+\.png"/,
  /<meta name="twitter:card" content="summary_large_image"/,
  /<script type="application\/ld\+json">/,
];

async function waitForServer() {
  for (let attempt = 0; attempt < 50; attempt++) {
    if (
      await fetch(`${origin}/robots.txt`).then(
        () => true,
        () => false
      )
    )
      return;
    await sleep(200);
  }
  throw new Error('Preview server did not start');
}

const failures = [];
try {
  await waitForServer();
  for (const route of routes) {
    const response = await fetch(origin + route.path, { redirect: 'manual' });
    const problems = [];
    if (response.status !== route.status) problems.push(`status ${response.status}`);
    const type = response.headers.get('content-type') ?? '';
    if (route.type && !type.startsWith(route.type)) problems.push(`type ${type}`);
    const location = response.headers.get('location');
    if (route.location && !location?.endsWith(route.location))
      problems.push(`location ${location}`);
    if (route.html) {
      const body = await response.text();
      for (const tag of HEAD_TAGS) if (!tag.test(body)) problems.push(`missing ${tag}`);
      if ((body.match(/<h1[\s>]/g) ?? []).length !== 1) problems.push('needs exactly one h1');
    }
    console.log(`${problems.length ? '✗' : '✓'} ${route.path} ${problems.join(', ')}`);
    if (problems.length) failures.push(route.path);
  }
} finally {
  server.kill();
}
if (failures.length) {
  console.error(`${failures.length} route check(s) failed`);
  process.exit(1);
}
