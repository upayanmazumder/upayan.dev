import { afterEach, describe, expect, it, vi } from 'vitest';
import * as z from 'zod';

import { createStatsApi, statsUrl } from '../stats-api';

const schema = z.object({ value: z.number() });
const json = (body: unknown, status = 200) =>
  new Response(JSON.stringify(body), { status, headers: { 'Content-Type': 'application/json' } });

describe('statsUrl', () => {
  it('keeps a path prefix in the base URL', () => {
    expect(statsUrl('https://host/v1/', '/api/stats').href).toBe('https://host/v1/api/stats');
  });

  it('adds only defined, non-empty params', () => {
    const url = statsUrl('https://host', 'devjourney', {
      path: 'a b/c.md',
      empty: '',
      none: undefined,
    });
    expect(url.href).toBe('https://host/devjourney?path=a+b%2Fc.md');
  });
});

describe('createStatsApi', () => {
  afterEach(() => {
    vi.useRealTimers();
    vi.restoreAllMocks();
  });

  it('does not fetch for an already-aborted caller', async () => {
    const fetchImpl = vi.fn<typeof fetch>();
    const result = await createStatsApi('https://host', fetchImpl).get('/x', {
      schema,
      cache: 'no-store',
      signal: AbortSignal.abort(),
    });
    expect(result).toEqual({ ok: false, reason: 'network' });
    expect(fetchImpl).not.toHaveBeenCalled();
  });

  it('stops without retrying when the caller aborts during fetch', async () => {
    vi.useFakeTimers();
    const controller = new AbortController();
    const fetchImpl = vi.fn<typeof fetch>().mockImplementation((_url, init) => {
      const { promise, reject } = Promise.withResolvers<Response>();
      init!.signal!.addEventListener('abort', () => reject(init!.signal!.reason), { once: true });
      return promise;
    });
    const result = createStatsApi('https://host', fetchImpl).get('/x', {
      schema,
      cache: 'no-store',
      signal: controller.signal,
    });
    controller.abort();
    expect(await result).toEqual({ ok: false, reason: 'network' });
    await vi.runAllTimersAsync();
    expect(fetchImpl).toHaveBeenCalledTimes(1);
    expect(vi.getTimerCount()).toBe(0);
  });

  it('classifies caller cancellation during body reading as network, not shape', async () => {
    vi.useFakeTimers();
    const controller = new AbortController();
    const reading = Promise.withResolvers<void>();
    const fetchImpl = vi.fn<typeof fetch>().mockImplementation(async (_url, init) => {
      const response = json({ value: 7 });
      vi.spyOn(response, 'json').mockImplementation(() => {
        const { promise, reject } = Promise.withResolvers<unknown>();
        init!.signal!.addEventListener('abort', () => reject(init!.signal!.reason), { once: true });
        reading.resolve();
        return promise;
      });
      return response;
    });
    const result = createStatsApi('https://host', fetchImpl).get('/x', {
      schema,
      cache: 'no-store',
      signal: controller.signal,
    });
    await reading.promise;
    controller.abort();
    expect(await result).toEqual({ ok: false, reason: 'network' });
    await vi.runAllTimersAsync();
    expect(fetchImpl).toHaveBeenCalledTimes(1);
    expect(vi.getTimerCount()).toBe(0);
  });

  it('clears an aborted retry delay without starting another fetch', async () => {
    vi.useFakeTimers();
    const controller = new AbortController();
    const fetchImpl = vi.fn<typeof fetch>().mockResolvedValue(json({}, 503));
    const result = createStatsApi('https://host', fetchImpl).get('/x', {
      schema,
      cache: 'no-store',
      signal: controller.signal,
    });
    await vi.advanceTimersByTimeAsync(0);
    expect(vi.getTimerCount()).toBe(1);
    controller.abort();
    expect(await result).toEqual({ ok: false, reason: 'network' });
    expect(vi.getTimerCount()).toBe(0);
    await vi.advanceTimersByTimeAsync(1000);
    expect(fetchImpl).toHaveBeenCalledTimes(1);
  });

  it.each([-1, NaN, Infinity])(
    'returns the existing failure for invalid timeout %s',
    async timeoutMs => {
      vi.useFakeTimers();
      const fetchImpl = vi.fn<typeof fetch>();
      const result = createStatsApi('https://host', fetchImpl).get('/x', {
        schema,
        cache: 'no-store',
        timeoutMs,
        retries: 1,
      });
      await vi.runAllTimersAsync();
      expect(await result).toEqual({ ok: false, reason: 'network' });
      expect(fetchImpl).not.toHaveBeenCalled();
    }
  );

  it.each(['fetch', 'body'] as const)('retains timeout retries during %s', async stage => {
    vi.useFakeTimers();
    vi.spyOn(AbortSignal, 'timeout').mockImplementation(ms => {
      const controller = new AbortController();
      setTimeout(() => controller.abort(new DOMException('Timed out', 'TimeoutError')), ms);
      return controller.signal;
    });
    const fetchImpl = vi.fn<typeof fetch>().mockImplementation((_url, init) => {
      const { promise, reject } = Promise.withResolvers<Response>();
      if (stage === 'fetch') {
        init!.signal!.addEventListener('abort', () => reject(init!.signal!.reason), { once: true });
        return promise;
      }
      const response = json({ value: 7 });
      vi.spyOn(response, 'json').mockImplementation(() => {
        const body = Promise.withResolvers<unknown>();
        init!.signal!.addEventListener('abort', () => body.reject(init!.signal!.reason), {
          once: true,
        });
        return body.promise;
      });
      return Promise.resolve(response);
    });
    const result = createStatsApi('https://host', fetchImpl).get('/x', {
      schema,
      cache: 'no-store',
      timeoutMs: 10,
      retries: 1,
    });
    await vi.runAllTimersAsync();
    expect(await result).toEqual({ ok: false, reason: 'timeout' });
    expect(fetchImpl).toHaveBeenCalledTimes(2);
    expect(vi.getTimerCount()).toBe(0);
  });
  it('reports missing configuration without calling fetch', async () => {
    const fetchImpl = vi.fn<typeof fetch>();
    const result = await createStatsApi(undefined, fetchImpl).get('/x', {
      schema,
      cache: 'no-store',
    });
    expect(result).toEqual({ ok: false, reason: 'config' });
    expect(fetchImpl).not.toHaveBeenCalled();
  });

  it('retries a transient 503 and returns the later success', async () => {
    const fetchImpl = vi
      .fn<typeof fetch>()
      .mockResolvedValueOnce(json({}, 503))
      .mockResolvedValueOnce(json({ value: 7 }));
    const result = await createStatsApi('https://host', fetchImpl).get('/x', {
      schema,
      cache: 'no-store',
    });
    expect(result).toEqual({ ok: true, data: { value: 7 }, status: 200 });
    expect(fetchImpl).toHaveBeenCalledTimes(2);
  });

  it('does not retry a 404', async () => {
    const fetchImpl = vi.fn<typeof fetch>().mockResolvedValue(json({}, 404));
    const result = await createStatsApi('https://host', fetchImpl).get('/x', {
      schema,
      cache: 'no-store',
      retries: 2,
    });
    expect(result).toEqual({ ok: false, reason: 'status', status: 404 });
    expect(fetchImpl).toHaveBeenCalledTimes(1);
  });

  it('gives up after the retry budget on network errors', async () => {
    const fetchImpl = vi.fn<typeof fetch>().mockRejectedValue(new TypeError('fetch failed'));
    const result = await createStatsApi('https://host', fetchImpl).get('/x', {
      schema,
      cache: 'no-store',
      retries: 1,
    });
    expect(result).toEqual({ ok: false, reason: 'network' });
    expect(fetchImpl).toHaveBeenCalledTimes(2);
  });

  it('accepts a listed error status when its body is usable', async () => {
    const fetchImpl = vi.fn<typeof fetch>().mockResolvedValue(json({ value: 1 }, 502));
    const result = await createStatsApi('https://host', fetchImpl).get('/x', {
      schema,
      cache: 'no-store',
      acceptStatus: status => status === 502,
    });
    expect(result).toEqual({ ok: true, data: { value: 1 }, status: 502 });
  });

  it('rejects an unexpected body shape without retrying', async () => {
    const fetchImpl = vi.fn<typeof fetch>().mockResolvedValue(json({ value: 'nope' }));
    const result = await createStatsApi('https://host', fetchImpl).get('/x', {
      schema,
      cache: { revalidate: 60 },
    });
    expect(result).toEqual({ ok: false, reason: 'shape' });
    expect(fetchImpl).toHaveBeenCalledTimes(1);
  });
});
