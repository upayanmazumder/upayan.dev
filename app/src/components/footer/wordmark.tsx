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
    let last = 0;
    // The drawn progress eases toward the scroll position (time constant ~370 ms, independent of the
    // display's refresh rate), so the letters trail the scroll slowly.
    const tick = (now: number) => {
      const step = last ? 1 - Math.exp(-(now - last) / 370) : 0.045;
      last = now;
      shown = shown < 0 ? target : shown + (target - shown) * step;
      if (Math.abs(target - shown) < 0.001) shown = target;
      el.style.setProperty('--p', shown.toFixed(4));
      if (shown === target) {
        frame = 0;
        last = 0;
      } else {
        frame = requestAnimationFrame(tick);
      }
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
    // Content above (live tiles, lazy widgets) can change the page height without a scroll event.
    const resize = new ResizeObserver(measure);
    resize.observe(document.body);
    return () => {
      cancelAnimationFrame(frame);
      window.removeEventListener('scroll', measure);
      window.removeEventListener('resize', measure);
      resize.disconnect();
    };
  }, [near]);

  return (
    // The fill boxes reach below the wordmark over the sitemap row, so the decoration must not take clicks.
    <div ref={ref} aria-hidden className="@container pointer-events-none pt-12 select-none">
      <p className="text-center font-display text-[21cqw] leading-[0.8] font-bold tracking-tight text-transparent [-webkit-text-stroke:1px_var(--color-line-strong)]">
        {[...WORD].map((letter, i) => (
          <span
            key={i}
            className="wordmark-letter relative inline-block"
            style={{ '--i': i } as CSSProperties}
          >
            {letter}
            {/* The 0.8 line height is shorter than the glyphs, and a text-clipped background only
                paints inside the box, so the box reaches past the cap top and the Y's descender. */}
            <span className="wordmark-fill absolute inset-x-0 -top-[0.2em] -bottom-[0.3em] bg-linear-to-b from-foreground/20 to-foreground/5 bg-clip-text pt-[0.2em] text-transparent [-webkit-text-stroke:0]">
              {letter}
            </span>
          </span>
        ))}
      </p>
    </div>
  );
}
