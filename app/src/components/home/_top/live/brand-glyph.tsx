import type { CSSProperties } from 'react';
import type { SimpleIcon } from 'simple-icons';

import { readable } from '@/components/ui/brand-color';
import { cn } from '@/lib/utils';

/**
 * A tile's brand glyph, the island counterpart of `BrandIcon.astro`. It takes the icon itself, so
 * the live tiles ship only the three paths they use. Gray until its tile is hovered or focused.
 */
export function BrandGlyph({ icon, className }: { icon: SimpleIcon; className?: string }) {
  return (
    <svg
      data-brand
      style={{ '--brand': readable(icon.hex) } as CSSProperties}
      viewBox="0 0 24 24"
      fill="currentColor"
      aria-hidden
      className={cn('size-4 shrink-0', className)}
    >
      <path d={icon.path} />
    </svg>
  );
}
