import { act, type ReactElement } from 'react';
import { hydrateRoot } from 'react-dom/client';
import { renderToString } from 'react-dom/server';
import { afterEach, beforeAll, describe, expect, it, vi } from 'vitest';

import { CertificatesGallery } from '@/components/certificates/certificates-gallery';
import { CopyButton } from '@/components/devjourney/copy-button';
import { CopyEmailButton } from '@/components/footer/copy-email-button';
import { FooterClock } from '@/components/footer/footer-clock';
import { Wordmark } from '@/components/footer/wordmark';
import { Heatmap } from '@/components/home/_top/contributions/heatmap';
import { HeroMeta } from '@/components/home/_top/hero/hero-meta';
import { NowGrid } from '@/components/home/_top/live/now-grid';
import { PresenceLine } from '@/components/home/_top/live/presence-line';
import { Toaster } from '@/components/ui/sonner';

beforeAll(() => {
  (globalThis as { IS_REACT_ACT_ENVIRONMENT?: boolean }).IS_REACT_ACT_ENVIRONMENT = true;
  // jsdom lacks these browser APIs; the islands only need them to exist.
  vi.stubGlobal(
    'IntersectionObserver',
    class {
      observe() {}
      disconnect() {}
      unobserve() {}
    }
  );
  vi.stubGlobal(
    'ResizeObserver',
    class {
      observe() {}
      disconnect() {}
      unobserve() {}
    }
  );
  vi.stubGlobal(
    'matchMedia',
    () => ({ matches: false, addEventListener() {}, removeEventListener() {} }) as never
  );
  HTMLCanvasElement.prototype.getContext = () => null;
});

afterEach(() => {
  document.body.innerHTML = '';
  window.history.replaceState(null, '', '/');
});

const weeks = [
  {
    days: [
      { date: '2026-12-13', count: 0, level: 0 },
      { date: '2026-12-14', count: 3, level: 2 },
    ],
  },
];

/** Server-renders an island, hydrates that HTML the way Astro does, and returns React's complaints. */
async function hydrate(island: ReactElement) {
  const container = document.createElement('div');
  container.innerHTML = renderToString(island);
  document.body.append(container);
  const errors: unknown[] = [];
  const consoleError = vi.spyOn(console, 'error').mockImplementation(error => errors.push(error));
  await act(async () => {
    hydrateRoot(container, island, { onRecoverableError: error => errors.push(error) });
  });
  consoleError.mockRestore();
  return errors;
}

describe('islands hydrate the prerendered HTML without mismatches', () => {
  it.each([
    ['HeroMeta', <HeroMeta key="a" className="mt-5" />],
    ['PresenceLine', <PresenceLine key="a" className="mt-6" />],
    ['NowGrid', <NowGrid key="a" />],
    ['Heatmap', <Heatmap key="a" weeks={weeks} />],
    ['CertificatesGallery', <CertificatesGallery key="a" />],
    ['CopyEmailButton', <CopyEmailButton key="a" />],
    ['CopyButton', <CopyButton key="a" text="print('hi')" />],
    ['FooterClock', <FooterClock key="a" />],
    ['Wordmark', <Wordmark key="a" />],
    ['Toaster', <Toaster key="a" />],
  ])('%s', async (_name, island) => {
    vi.stubGlobal(
      'fetch',
      vi.fn(() => new Promise(() => {}))
    );
    expect(await hydrate(island)).toEqual([]);
  });

  it('CertificatesGallery applies a ?group= filter after hydrating', async () => {
    window.history.replaceState(null, '', '/certificates?group=GitHub');
    const island = <CertificatesGallery />;
    expect(await hydrate(island)).toEqual([]);
    expect(document.querySelector('[aria-pressed="true"]')?.textContent).toBe('GitHub');
  });
});
