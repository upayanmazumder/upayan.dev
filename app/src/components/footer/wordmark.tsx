'use client';

import { useEffect, useRef, type CSSProperties } from 'react';

import { useInViewport } from '@/hooks/use-active';

const WORD = 'UPAYAN';

/**
 * Name at the foot of every page. Its letters rise in as outlines and then fill, tied to scroll position:
 * `--p` goes from 0 when the wordmark's top reaches the bottom of the viewport to 1 at the end of
 * the page, so the effect always finishes exactly as the page bottoms out.
 */
export function Wordmark() {
  const ref = useRef<HTMLDivElement>(null);
  // Listen only while the footer is within a screen of the viewport.
  const near = useInViewport(ref, '100% 0px');

  useEffect(() => {
    const el = ref.current;
    if (!el || !near) return;
    let frame = 0;
    let shown = -1;
    let target = 0;
    // The drawn progress eases toward the scroll position, so the letters trail the scroll slowly.
    const tick = () => {
      shown = shown < 0 ? target : shown + (target - shown) * 0.045;
      if (Math.abs(target - shown) < 0.001) shown = target;
      el.style.setProperty('--p', shown.toFixed(4));
      frame = shown === target ? 0 : requestAnimationFrame(tick);
    };
    const measure = () => {
      const root = document.documentElement;
      const start = el.getBoundingClientRect().top + window.scrollY - window.innerHeight;
      const end = root.scrollHeight - window.innerHeight;
      const progress = end > start ? (window.scrollY - start) / (end - start) : 1;
      target = Math.min(1, Math.max(0, progress));
      if (!frame) frame = requestAnimationFrame(tick);
    };
    measure();
    window.addEventListener('scroll', measure, { passive: true });
    window.addEventListener('resize', measure);
    return () => {
      cancelAnimationFrame(frame);
      window.removeEventListener('scroll', measure);
      window.removeEventListener('resize', measure);
    };
  }, [near]);

  return (
    <div ref={ref} aria-hidden className="@container pt-12 select-none">
      <p className="text-center font-display text-[21cqw] leading-[0.8] font-bold tracking-tight text-transparent [-webkit-text-stroke:1px_var(--color-line-strong)]">
        {[...WORD].map((letter, i) => (
          <span
            key={i}
            className="wordmark-letter relative inline-block"
            style={{ '--i': i } as CSSProperties}
          >
            {letter}
            <span className="wordmark-fill absolute inset-0 bg-linear-to-b from-foreground/20 to-foreground/5 bg-clip-text text-transparent [-webkit-text-stroke:0]">
              {letter}
            </span>
          </span>
        ))}
      </p>
    </div>
  );
}
