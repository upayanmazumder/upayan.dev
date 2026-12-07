'use client';

import { BrandIcon } from '@/components/ui/brand-icon';

import { shortDuration } from './format';
import { LiveTile, TileSkeleton, TileUnavailable } from './live-tile';
import type { LiveSpotify } from './types';
import { useNow } from './use-now';

interface SpotifyTileProps {
  data: LiveSpotify | null | undefined;
  loading: boolean;
  /** Epoch ms when `data` arrived; seeds the clocks so they never start before it. */
  receivedAt: number;
  /** Panel on screen and tab visible; the progress clock runs only then. */
  active: boolean;
  className?: string;
}

export function SpotifyTile({ data, loading, receivedAt, active, className }: SpotifyTileProps) {
  const track = data && data.state !== 'idle' ? data.track : null;
  const playing = data?.state === 'playing';

  return (
    <LiveTile
      label="Spotify"
      icon={<BrandIcon icon="siSpotify" name="Spotify" className="size-3.5" />}
      aside={
        playing ? (
          <>
            <span aria-hidden className="size-1.5 rounded-full bg-tint" />
            Now playing
          </>
        ) : data?.state === 'paused' ? (
          'Paused'
        ) : data?.state === 'recent' ? (
          'Last played'
        ) : null
      }
      className={className}
    >
      {loading ? (
        <TileSkeleton lines={3} />
      ) : !data ? (
        <TileUnavailable what="Spotify" />
      ) : !track ? (
        <p className="text-sm text-muted-foreground">Nothing playing right now.</p>
      ) : (
        <div className="flex items-center gap-3">
          {track.art ? (
            // eslint-disable-next-line @next/next/no-img-element
            <img
              data-mono
              src={track.art}
              alt={track.album ? `${track.album} cover` : ''}
              width={48}
              height={48}
              loading="lazy"
              className="size-12 shrink-0 rounded-md border border-line object-cover"
            />
          ) : null}
          <div className="flex min-w-0 flex-1 flex-col gap-1">
            {track.url ? (
              <a
                href={track.url}
                target="_blank"
                rel="noreferrer"
                className="truncate font-ui text-sm font-semibold underline-offset-4 hover:underline"
              >
                {track.title}
              </a>
            ) : (
              <p className="truncate font-ui text-sm font-semibold">{track.title}</p>
            )}
            <p className="truncate text-sm text-muted-foreground">{track.artists.join(', ')}</p>
            {track.album ? (
              <p className="truncate font-mono text-[0.7rem] text-muted-foreground/70">
                {track.album}
              </p>
            ) : null}
            {data.state === 'playing' && data.progressMs !== null && track.durationMs ? (
              <Progress
                progressMs={data.progressMs}
                durationMs={track.durationMs}
                measuredAt={data.measuredAt}
                since={receivedAt}
                active={active}
              />
            ) : data.state === 'recent' && data.playedAt ? (
              <PlayedAgo playedAt={Date.parse(data.playedAt)} since={receivedAt} active={active} />
            ) : null}
          </div>
        </div>
      )}
    </LiveTile>
  );
}

const clock = (ms: number) => {
  const total = Math.floor(ms / 1000);
  return `${Math.floor(total / 60)}:${String(total % 60).padStart(2, '0')}`;
};

function PlayedAgo({
  playedAt,
  since,
  active,
}: {
  playedAt: number;
  since: number;
  active: boolean;
}) {
  const now = useNow(since, 30_000, active);
  return (
    <p className="mt-1 font-mono text-xs text-muted-foreground">
      {shortDuration((now - playedAt) / 1000)} ago
    </p>
  );
}

function Progress({
  progressMs,
  durationMs,
  measuredAt,
  since,
  active,
}: {
  progressMs: number;
  durationMs: number;
  measuredAt: number;
  since: number;
  active: boolean;
}) {
  const now = useNow(since, 1000, active);
  // Extrapolate from when the API read the player, not from when this browser got the (possibly
  // cached) payload; otherwise every poll pulls the bar back by the cache age.
  const elapsed = Math.min(durationMs, Math.max(0, progressMs + (now - measuredAt)));
  return (
    <div className="mt-1 flex items-center gap-3 font-mono text-[0.7rem] text-muted-foreground tabular-nums">
      <span>{clock(elapsed)}</span>
      <span
        role="progressbar"
        aria-label="Track progress"
        aria-valuemin={0}
        aria-valuemax={Math.round(durationMs / 1000)}
        aria-valuenow={Math.round(elapsed / 1000)}
        className="relative h-0.5 flex-1 overflow-hidden rounded-full bg-surface-2"
      >
        <span
          className="absolute inset-0 origin-left bg-tint/70"
          style={{ transform: `scaleX(${elapsed / durationMs})` }}
        />
      </span>
      <span>{clock(durationMs)}</span>
    </div>
  );
}
