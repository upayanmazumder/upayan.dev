'use client';

import { usePathname, useRouter } from 'next/navigation';

import { useUiStore } from '@/stores/ui-store';

type LinkKind = 'external' | 'scheme' | 'anchor' | 'route';

export function linkKind(href: string): LinkKind {
  if (/^https?:\/\//.test(href) || href.endsWith('.pdf')) return 'external';
  if (/^(tel|mailto):/.test(href)) return 'scheme';
  if (href === '/' || href.startsWith('/#')) return 'anchor';
  return 'route';
}

/** CSS supplies the smoothness (reduced-motion aware) and the sticky-header offset. */
function scrollTo(href: string) {
  const hash = href.slice(1);
  if (hash) document.getElementById(hash.slice(1))?.scrollIntoView();
  else window.scrollTo({ top: 0 });
}

/** Navigation for the palette: closes it, then routes, scrolls, or opens a new tab. */
export function useNavAction() {
  const router = useRouter();
  const pathname = usePathname();
  const closePalette = useUiStore(state => state.closePalette);

  const go = (href: string) => {
    closePalette();
    switch (linkKind(href)) {
      case 'external':
        window.open(href, '_blank', 'noopener,noreferrer');
        return;
      case 'scheme':
        window.location.assign(href);
        return;
      case 'anchor':
        // Two frames let the overlay cleanup unlock scrolling first.
        if (pathname === '/')
          requestAnimationFrame(() => requestAnimationFrame(() => scrollTo(href)));
        else router.push(href);
        return;
      default:
        router.push(href);
    }
  };

  return { go };
}
