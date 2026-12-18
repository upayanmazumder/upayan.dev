import { afterEach, describe, expect, it, vi } from 'vitest';

import { createStatsApi } from '@/api/stats-api';

import { GET } from '../route';

const injected = vi.hoisted(() => ({ get: vi.fn() }));
vi.mock('@/api/stats', () => ({ statsApi: injected }));

const request = () => new Request('https://site.test/api/live');

describe('GET /api/live', () => {
  afterEach(() => {
    vi.useRealTimers();
    vi.restoreAllMocks();
    injected.get.mockReset();
  });

  it('serves a usable partial 502 body with the shared cache policy', async () => {
    const fetchImpl = vi
      .fn<typeof fetch>()
      .mockResolvedValue(
        Response.json({ spotify: null, discord: null, pc: null }, { status: 502 })
      );
    injected.get.mockImplementation(createStatsApi('https://upstream.test', fetchImpl).get);
    const response = await GET(request());
    expect(response.status).toBe(200);
    expect(await response.json()).toEqual({ spotify: null, discord: null, pc: null });
    expect(response.headers.get('Cache-Control')).toBe(
      'public, max-age=0, s-maxage=5, stale-while-revalidate=5'
    );
    expect(fetchImpl).toHaveBeenCalledTimes(1);
  });

  it('keeps missing configuration errors uncached', async () => {
    const fetchImpl = vi.fn<typeof fetch>();
    injected.get.mockImplementation(createStatsApi(undefined, fetchImpl).get);
    const response = await GET(request());
    expect(response.status).toBe(503);
    expect(await response.json()).toEqual({
      message: 'Live stats are not configured',
      code: 'NOT_CONFIGURED',
    });
    expect(response.headers.get('Cache-Control')).toBe('no-store');
    expect(fetchImpl).not.toHaveBeenCalled();
  });

  it('keeps malformed upstream JSON errors uncached', async () => {
    const fetchImpl = vi.fn<typeof fetch>().mockResolvedValue(new Response('{invalid'));
    injected.get.mockImplementation(createStatsApi('https://upstream.test', fetchImpl).get);
    const response = await GET(request());
    expect(response.status).toBe(502);
    expect(await response.json()).toEqual({
      message: 'Live stats returned an unexpected shape',
      code: 'UPSTREAM_SHAPE',
    });
    expect(response.headers.get('Cache-Control')).toBe('no-store');
    expect(fetchImpl).toHaveBeenCalledTimes(1);
  });

  it('cancels the upstream fetch without another attempt', async () => {
    vi.useFakeTimers();
    const controller = new AbortController();
    const aborted = Promise.withResolvers<void>();
    const fetchImpl = vi.fn<typeof fetch>().mockImplementation((_url, init) => {
      const { promise, reject } = Promise.withResolvers<Response>();
      init!.signal!.addEventListener(
        'abort',
        () => {
          aborted.resolve();
          reject(init!.signal!.reason);
        },
        { once: true }
      );
      return promise;
    });
    injected.get.mockImplementation(createStatsApi('https://upstream.test', fetchImpl).get);
    const pending = GET(new Request('https://site.test/api/live', { signal: controller.signal }));
    controller.abort();
    await aborted.promise;
    const response = await pending;
    expect(response.status).toBe(504);
    expect(await response.json()).toEqual({
      message: 'Live stats are unreachable',
      code: 'UPSTREAM_UNREACHABLE',
    });
    expect(response.headers.get('Cache-Control')).toBe('no-store');
    await vi.runAllTimersAsync();
    expect(fetchImpl).toHaveBeenCalledTimes(1);
    expect(vi.getTimerCount()).toBe(0);
  });
});
