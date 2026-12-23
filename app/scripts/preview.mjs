// Serves the Vercel build output (`pnpm build`) on http://localhost:4321 for local checks, because the
// Vercel adapter has no `astro preview`. It follows `.vercel/output/config.json` routes in order,
// runs the server function in this process, and stands in for Vercel Image Optimization with sharp.
// It does not cache ISR responses; every request renders fresh.
import { createReadStream } from 'node:fs';
import { readFile, stat } from 'node:fs/promises';
import { createServer } from 'node:http';
import { extname, join, normalize } from 'node:path';
import { Readable } from 'node:stream';
import { pathToFileURL } from 'node:url';
import sharp from 'sharp';

const root = join(import.meta.dirname, '..', '.vercel', 'output');
const port = Number(process.env.PORT ?? 4321);
const config = JSON.parse(await readFile(join(root, 'config.json'), 'utf8'));

const functions = new Map();
async function loadFunction(name) {
  if (!functions.has(name)) {
    const dir = join(root, 'functions', `${name}.func`);
    const { handler } = JSON.parse(await readFile(join(dir, '.vc-config.json'), 'utf8'));
    functions.set(name, (await import(pathToFileURL(join(dir, handler)).href)).default);
  }
  return functions.get(name);
}

const TYPES = {
  '.html': 'text/html; charset=utf-8',
  '.css': 'text/css',
  '.js': 'text/javascript',
  '.json': 'application/json',
  '.webmanifest': 'application/manifest+json',
  '.txt': 'text/plain; charset=utf-8',
  '.xml': 'application/xml',
  '.svg': 'image/svg+xml',
  '.png': 'image/png',
  '.webp': 'image/webp',
  '.avif': 'image/avif',
  '.ico': 'image/x-icon',
  '.pdf': 'application/pdf',
  '.woff2': 'font/woff2',
};

/** Static file for a path, trying `path`, `path.html`, and `path/index.html` like Vercel does. */
async function staticFile(pathname) {
  const base = normalize(join(root, 'static', decodeURIComponent(pathname)));
  if (!base.startsWith(join(root, 'static'))) return null;
  for (const candidate of [base, `${base}.html`, join(base, 'index.html')]) {
    const info = await stat(candidate).catch(() => null);
    if (info?.isFile()) return candidate;
  }
  return null;
}

/** Vercel Image Optimization stand-in: `/_vercel/image?url=&w=&q=`, AVIF or WebP by `Accept`. */
async function optimizeImage(url, accept) {
  const width = Number(url.searchParams.get('w'));
  if (!config.images?.sizes?.includes(width)) return new Response('Invalid width', { status: 400 });
  const file = await staticFile(new URL(url.searchParams.get('url') ?? '', 'http://x').pathname);
  if (!file) return new Response('Not found', { status: 404 });
  const quality = Number(url.searchParams.get('q') ?? 75);
  const format = accept.includes('image/avif') ? 'avif' : 'webp';
  const image = sharp(file, { animated: true }).resize({ width, withoutEnlargement: true });
  // Like the hosted optimizer, formats it cannot read (icons) are served unchanged.
  const body = await image
    .toFormat(format, { quality })
    .toBuffer()
    .catch(() => null);
  if (!body)
    return new Response(await readFile(file), {
      headers: { 'Cache-Control': 'public, max-age=60' },
    });
  return new Response(body, {
    headers: { 'Content-Type': `image/${format}`, 'Cache-Control': 'public, max-age=60' },
  });
}

async function route(request) {
  const url = new URL(request.url);
  if (url.pathname === '/_vercel/image')
    return optimizeImage(url, request.headers.get('accept') ?? '');
  const extraHeaders = {};
  let filesystemChecked = false;
  for (const entry of config.routes) {
    if (entry.handle === 'filesystem') {
      filesystemChecked = true;
      const file = await staticFile(url.pathname);
      if (file) {
        return new Response(Readable.toWeb(createReadStream(file)), {
          headers: {
            'Content-Type': TYPES[extname(file)] ?? 'application/octet-stream',
            ...extraHeaders,
          },
        });
      }
      continue;
    }
    const match = new RegExp(entry.src).exec(url.pathname);
    if (!match) continue;
    const fill = value => value.replace(/\$(\d)/g, (_, i) => match[Number(i)] ?? '');
    if (entry.headers && entry.continue) {
      Object.assign(extraHeaders, entry.headers);
      continue;
    }
    if (entry.status && entry.headers?.Location) {
      return new Response(null, {
        status: entry.status,
        headers: { Location: fill(entry.headers.Location) },
      });
    }
    if (entry.dest?.startsWith('/') && filesystemChecked && !entry.dest.startsWith('/_isr')) {
      const file = await staticFile(new URL(entry.dest, url).pathname);
      if (file) {
        return new Response(await readFile(file), {
          status: entry.status ?? 200,
          headers: { 'Content-Type': TYPES[extname(file)] ?? 'text/html; charset=utf-8' },
        });
      }
    }
    if (entry.dest) {
      const destination = new URL(fill(entry.dest).replace(/^(?!\/)/, '/'), url);
      // The ISR function receives the original query too, as Vercel passes it (`passQuery`).
      for (const [key, value] of url.searchParams) destination.searchParams.set(key, value);
      const name = destination.pathname.slice(1);
      const handler = await loadFunction(name);
      if (name !== '_isr') destination.pathname = url.pathname;
      return handler.fetch(new Request(destination, request));
    }
  }
  return new Response('Not found', { status: 404 });
}

createServer(async (req, res) => {
  try {
    const request = new Request(new URL(req.url ?? '/', `http://${req.headers.host}`), {
      method: req.method,
      headers: Object.entries(req.headers).flatMap(([key, value]) =>
        value === undefined ? [] : [[key, Array.isArray(value) ? value.join(', ') : value]]
      ),
    });
    const response = await route(request);
    res.writeHead(response.status, Object.fromEntries(response.headers));
    if (response.body && req.method !== 'HEAD') Readable.fromWeb(response.body).pipe(res);
    else res.end();
  } catch (error) {
    console.error(error);
    res.writeHead(500).end('Preview error');
  }
}).listen(port, () => console.log(`Previewing .vercel/output on http://localhost:${port}`));
