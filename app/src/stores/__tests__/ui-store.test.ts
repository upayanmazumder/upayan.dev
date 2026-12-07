import { beforeEach, describe, expect, it } from 'vitest';

import { useUiStore } from '../ui-store';

describe('useUiStore palette', () => {
  beforeEach(() => {
    useUiStore.setState({ paletteOpen: false });
  });

  it('togglePalette twice ends closed', () => {
    const { togglePalette } = useUiStore.getState();
    togglePalette();
    togglePalette();
    expect(useUiStore.getState().paletteOpen).toBe(false);
  });

  it('openPalette is idempotent and closePalette closes', () => {
    const { openPalette, closePalette } = useUiStore.getState();
    openPalette();
    openPalette();
    expect(useUiStore.getState().paletteOpen).toBe(true);
    closePalette();
    expect(useUiStore.getState().paletteOpen).toBe(false);
  });
});
