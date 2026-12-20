import { afterAll, afterEach, describe, expect, it, vi } from 'vitest';

import { getContents } from '../contents';

vi.hoisted(() => vi.stubEnv('API_URL', 'https://stats.example'));

const entry = (name: string, type: 'dir' | 'file' = 'dir') => ({
  name,
  path: `R/${name}`,
  sha: name,
  size: 0,
  type,
  html_url: null,
  download_url: null,
});

function proxy(initial: unknown) {
  let current = JSON.stringify(initial);
  let status = 200;
  let cached: string | undefined;
  // Model a persistent framework fetch cache after the proxy has refreshed its own data.
  vi.stubGlobal(
    'fetch',
    vi.fn<typeof fetch>().mockImplementation(async (_url, init) => {
      const { next } = (init ?? {}) as RequestInit & { next?: { revalidate: number } };
      let body = current;
      let responseStatus = status;
      if (init?.cache !== 'no-store' && next?.revalidate) {
        cached ??= status === 200 ? current : undefined;
        if (cached !== undefined) {
          body = cached;
          responseStatus = 200;
        }
      }
      return new Response(body, {
        status: responseStatus,
        headers: { 'Content-Type': 'application/json' },
      });
    })
  );
  return (body: unknown, nextStatus = 200) => {
    current = JSON.stringify(body);
    status = nextStatus;
  };
}

afterEach(() => vi.unstubAllGlobals());
afterAll(() => vi.unstubAllEnvs());

describe('DevJourney contents freshness', () => {
  it('shows renamed folders after the proxy refreshes the directory', async () => {
    const publish = proxy([entry('Assessments')]);
    expect(await getContents('R')).toEqual({ status: 'dir', entries: [entry('Assessments')] });

    publish([entry('VIT'), entry('README.md', 'file')]);

    expect(await getContents('R')).toEqual({
      status: 'dir',
      entries: [entry('VIT'), entry('README.md', 'file')],
    });
  });

  it('shows updated file content after the proxy refreshes the file', async () => {
    const original = { ...entry('README.md', 'file'), encoding: 'base64', content: 'b2xk' };
    const updated = { ...original, sha: 'updated', content: 'bmV3' };
    const publish = proxy(original);
    expect(await getContents('R/README.md')).toEqual({ status: 'file', file: original });

    publish(updated);

    expect(await getContents('R/README.md')).toEqual({ status: 'file', file: updated });
  });

  it('stops showing a file that the proxy now reports as missing', async () => {
    const file = entry('README.md', 'file');
    const publish = proxy(file);
    expect(await getContents('R/README.md')).toEqual({ status: 'file', file });

    publish({ error: 'GitHub contents request failed', status: 404 }, 404);

    expect(await getContents('R/README.md')).toEqual({ status: 'missing' });
  });
});
