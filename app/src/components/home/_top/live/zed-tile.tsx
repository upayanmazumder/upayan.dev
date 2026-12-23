import { siZedindustries } from 'simple-icons';

import { cn } from '@/lib/utils';

import { BrandGlyph } from './brand-glyph';
import { shortDuration } from './format';
import { LiveTile, TileSkeleton, TileUnavailable } from './live-tile';
import type { LivePc, LiveZed } from './types';
import { useNow } from './use-now';

interface ZedTileProps {
  /** Editor activity rides on the signed PC report. */
  pc: LivePc | null | undefined;
  loading: boolean;
  /** Epoch ms when `pc` arrived; seeds the clocks so they never start before it. */
  receivedAt: number;
  /** Panel on screen and tab visible; the session timer runs only then. */
  active: boolean;
  className?: string;
}

export function ZedTile({ pc, loading, receivedAt, active, className }: ZedTileProps) {
  const zed = pc?.zed ?? null;

  return (
    <LiveTile
      label="Zed"
      icon={<BrandGlyph icon={siZedindustries} className="size-3.5" />}
      aside={zed ? (zed.active ? 'Editing now' : 'Last session') : null}
      className={className}
    >
      {loading ? (
        <TileSkeleton />
      ) : !pc ? (
        <TileUnavailable what="My editor" />
      ) : !zed ? (
        <p className="text-sm text-muted-foreground">Not in the editor right now.</p>
      ) : (
        <div className="mt-auto flex items-end justify-between gap-4">
          <div className="flex min-w-0 flex-col gap-1">
            <p
              className={cn(
                'truncate font-mono text-base',
                zed.active ? 'text-foreground' : 'text-muted-foreground'
              )}
            >
              {zed.file}
            </p>
            <p className="truncate text-sm text-muted-foreground">
              in <span className="text-foreground/85">{zed.workspace}</span>
            </p>
          </div>
          {zed.active ? (
            <Session zed={zed} since={receivedAt} active={active} />
          ) : (
            <LastSession zed={zed} since={receivedAt} active={active} />
          )}
        </div>
      )}
    </LiveTile>
  );
}

const pad = (n: number) => String(n).padStart(2, '0');

/** Running session timer: the length at `lastActiveAt` plus the time since, ticking every second. */
function Session({ zed, since, active }: { zed: LiveZed; since: number; active: boolean }) {
  const now = useNow(since, 1000, active);
  // Measured from the report's own clock, so every poll continues the count instead of resetting it.
  const total = Math.max(0, Math.floor(zed.activeSeconds + now / 1000 - zed.lastActiveAt));
  const hours = Math.floor(total / 3600);
  const minutes = Math.floor((total % 3600) / 60);
  const seconds = total % 60;

  return (
    <span
      role="timer"
      aria-label={`Session ${hours} hours ${minutes} minutes ${seconds} seconds`}
      className="shrink-0 font-mono text-lg text-foreground tabular-nums"
    >
      {hours > 0 ? `${hours}:${pad(minutes)}:${pad(seconds)}` : `${minutes}:${pad(seconds)}`}
    </span>
  );
}

/** The finished session: its length and how long ago it ended. */
function LastSession({ zed, since, active }: { zed: LiveZed; since: number; active: boolean }) {
  const now = useNow(since, 30_000, active);
  return (
    <span className="shrink-0 text-right font-mono text-xs text-muted-foreground">
      {shortDuration(zed.activeSeconds)} session
      <br />
      {shortDuration(now / 1000 - zed.lastActiveAt)} ago
    </span>
  );
}
