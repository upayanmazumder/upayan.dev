'use client';

import { Search } from 'lucide-react';

import { buttonVariants } from '@/components/ui/button';
import { useUiStore } from '@/stores/ui-store';

import { preloadPalette } from './lazy-overlays';
import { PALETTE_ID } from './site-nav';
import { useModKey } from './use-mod-key';

/** Header trigger for the Cmd/Ctrl+K palette; the only way to open it on touch screens. */
export function PaletteButton() {
  const paletteOpen = useUiStore(state => state.paletteOpen);
  const togglePalette = useUiStore(state => state.togglePalette);
  const modKey = useModKey();

  return (
    <button
      type="button"
      aria-haspopup="dialog"
      aria-expanded={paletteOpen}
      aria-controls={PALETTE_ID}
      aria-label="Search pages, projects and links"
      onClick={togglePalette}
      onPointerEnter={preloadPalette}
      onFocus={preloadPalette}
      className={buttonVariants({ variant: 'outline', size: 'sm' })}
    >
      <Search aria-hidden />
      <span className="max-sm:sr-only">Search</span>
      <kbd className="hidden font-mono text-[0.625rem] text-muted-foreground sm:inline">
        {modKey}K
      </kbd>
    </button>
  );
}
