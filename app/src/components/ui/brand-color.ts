/** Brand hex, or the foreground when its WCAG relative luminance is under 0.11 (< 3:1 on #0a0a0a). */
export function readable(hex: string): string {
  const [r, g, b] = [0, 2, 4].map(i => {
    const c = parseInt(hex.slice(i, i + 2), 16) / 255;
    return c <= 0.04045 ? c / 12.92 : ((c + 0.055) / 1.055) ** 2.4;
  }) as [number, number, number];
  const luminance = 0.2126 * r + 0.7152 * g + 0.0722 * b;
  return luminance < 0.11 ? 'var(--foreground)' : `#${hex}`;
}
