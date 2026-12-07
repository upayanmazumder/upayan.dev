import dynamic from 'next/dynamic';

// The palette is only needed after a user action, so its code (cmdk, brand icons) stays out of the initial bundle.
// Intent (hover or focus on a trigger, or holding the modifier) starts the fetch before the click lands.
let paletteRequested = false;

export function preloadPalette() {
  if (paletteRequested) return;
  paletteRequested = true;
  void import('./command-palette');
}

export const CommandPalette = dynamic(
  () => import('./command-palette').then(mod => mod.CommandPalette),
  { ssr: false }
);
