import type { ReactNode } from 'react';

import { cn } from '@/lib/utils';

interface LiveTileProps {
  label: string;
  icon: ReactNode;
  /** Short state at the top right, e.g. "Now playing". */
  aside?: ReactNode;
  className?: string;
  children: ReactNode;
}

/** Card for one live provider in the Now section. */
export function LiveTile({ label, icon, aside, className, children }: LiveTileProps) {
  return (
    <article
      data-hover-scope
      className={cn(
        'flex min-h-32 min-w-0 flex-col gap-3 rounded-lg border border-line bg-surface/50 p-4 transition-colors hover:border-line-strong',
        className
      )}
    >
      <header className="flex items-center justify-between gap-3">
        <h3 className="flex items-center gap-2 label">
          <span className="flex size-4 items-center justify-center text-muted-foreground">
            {icon}
          </span>
          {label}
        </h3>
        {aside ? (
          <span className="flex items-center gap-2 font-mono text-[0.65rem] text-muted-foreground tabular-nums">
            {aside}
          </span>
        ) : null}
      </header>
      {children}
    </article>
  );
}

/** Calm state for a provider that did not answer. */
export function TileUnavailable({ what }: { what: string }) {
  return (
    <div className="flex flex-col gap-1">
      <p className="font-ui text-sm text-muted-foreground">Unavailable</p>
      <p className="text-xs text-muted-foreground/70">{what} is not reachable right now.</p>
    </div>
  );
}

/** Shimmering bars while the first poll is in flight. */
export function TileSkeleton({ lines = 2 }: { lines?: number }) {
  return (
    <div aria-hidden className="flex flex-col gap-2.5 py-1">
      {Array.from({ length: lines }, (_, i) => (
        <span
          key={i}
          className="h-3 animate-pulse rounded bg-surface-2 motion-reduce:animate-none"
          style={{ width: `${70 - i * 22}%` }}
        />
      ))}
    </div>
  );
}
