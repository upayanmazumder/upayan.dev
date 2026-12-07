'use client';

import { useRef } from 'react';

import { useActive } from '@/hooks/use-active';

import { DiscordTile } from './discord-tile';
import { MachineTile } from './machine-tile';
import { SpotifyTile } from './spotify-tile';
import { useLive } from './use-live';
import { ZedTile } from './zed-tile';

/**
 * The four live tiles over one shared `/api/live` query. It polls only while the grid is within a
 * screen of the viewport, and the clocks run only while it is on screen.
 */
export function NowGrid() {
  const ref = useRef<HTMLDivElement>(null);
  const near = useActive(ref, '100% 0px');
  const active = useActive(ref);
  const { data, isPending, isError, dataUpdatedAt } = useLive(near);
  const loading = isPending && !isError;

  return (
    <div ref={ref} className="grid gap-3 sm:grid-cols-2">
      <SpotifyTile
        data={data?.spotify}
        loading={loading}
        receivedAt={dataUpdatedAt}
        active={active}
      />
      <DiscordTile data={data?.discord} loading={loading} active={active} />
      <MachineTile data={data?.pc} loading={loading} receivedAt={dataUpdatedAt} active={active} />
      <ZedTile pc={data?.pc} loading={loading} receivedAt={dataUpdatedAt} active={active} />
    </div>
  );
}
