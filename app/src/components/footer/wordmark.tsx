import type { CSSProperties } from 'react';

const WORD = 'UPAYAN';

/** Outlined name at the foot of every page. Letters rise in one by one as it scrolls into view (CSS only). */
export function Wordmark() {
  return (
    <div aria-hidden className="wordmark @container pt-12 select-none">
      <p className="text-center font-display text-[21cqw] leading-[0.8] font-bold tracking-tight text-transparent [-webkit-text-stroke:1px_var(--color-line-strong)]">
        {[...WORD].map((letter, i) => (
          <span
            key={i}
            className="wordmark-letter inline-block"
            style={{ '--i': i } as CSSProperties}
          >
            {letter}
          </span>
        ))}
      </p>
    </div>
  );
}
