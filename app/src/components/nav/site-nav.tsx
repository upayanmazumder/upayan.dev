'use client';

import { useEffect, useRef, useState } from 'react';
import { usePathname } from 'next/navigation';

import { useUiStore } from '@/stores/ui-store';

import { CommandPalette, preloadPalette } from './lazy-overlays';
import { useOverlayLock } from './use-overlay-lock';

export const PALETTE_ID = 'command-palette';

/** Cmd/Ctrl+K palette orchestration: shortcut, lazy load, scroll lock, and focus return. */
export function SiteNav() {
  const paletteOpen = useUiStore(state => state.paletteOpen);
  const togglePalette = useUiStore(state => state.togglePalette);
  const closePalette = useUiStore(state => state.closePalette);
  const pathname = usePathname();

  // Once loaded the palette stays mounted; it renders nothing while closed.
  const [paletteLoaded, setPaletteLoaded] = useState(paletteOpen);
  if (paletteOpen && !paletteLoaded) setPaletteLoaded(true);

  const rootRef = useRef<HTMLDivElement>(null);
  const paletteRef = useRef<HTMLDivElement>(null);

  useOverlayLock(paletteOpen, rootRef, paletteRef);

  useEffect(() => {
    const onKeyDown = (event: KeyboardEvent) => {
      // Holding the modifier is intent for Cmd/Ctrl+K: fetch the palette before K lands.
      if (event.key === 'Meta' || event.key === 'Control') preloadPalette();
      else if ((event.metaKey || event.ctrlKey) && event.key.toLowerCase() === 'k') {
        event.preventDefault();
        togglePalette();
      } else if (event.key === 'Escape' && useUiStore.getState().paletteOpen) {
        event.preventDefault();
        closePalette();
      }
    };
    window.addEventListener('keydown', onKeyDown);
    return () => window.removeEventListener('keydown', onKeyDown);
  }, [togglePalette, closePalette]);

  // Back/forward navigation while the palette is open should not leave it covering the new page.
  useEffect(() => {
    closePalette();
  }, [pathname, closePalette]);

  // Focus returns to whatever opened the palette.
  const wasOpen = useRef(false);
  const opener = useRef<HTMLElement | null>(null);
  useEffect(() => {
    const was = wasOpen.current;
    wasOpen.current = paletteOpen;
    if (!was && paletteOpen) {
      opener.current =
        document.activeElement instanceof HTMLElement ? document.activeElement : null;
      return;
    }
    if (!was || paletteOpen) return;
    const target = opener.current;
    opener.current = null;
    if (target && target !== document.body && target.isConnected)
      target.focus({ preventScroll: true });
  }, [paletteOpen]);

  return (
    <div ref={rootRef} data-site-nav>
      {paletteLoaded && <CommandPalette ref={paletteRef} id={PALETTE_ID} open={paletteOpen} />}
    </div>
  );
}
