import { create } from 'zustand';

interface UiState {
  paletteOpen: boolean;
  openPalette: () => void;
  closePalette: () => void;
  /** Opens the palette, or closes it if it is already open. */
  togglePalette: () => void;
}

/** Read with an inline selector, e.g. `useUiStore(state => state.paletteOpen)`. */
export const useUiStore = create<UiState>()(set => ({
  paletteOpen: false,
  openPalette: () => set({ paletteOpen: true }),
  closePalette: () => set({ paletteOpen: false }),
  togglePalette: () => set(state => ({ paletteOpen: !state.paletteOpen })),
}));
