import { siDiscord } from 'simple-icons';

import { cn } from '@/lib/utils';

import { BrandGlyph } from './brand-glyph';
import { DISCORD_STATUS } from './discord-status';
import { LiveTile, TileSkeleton, TileUnavailable } from './live-tile';
import type { LiveDiscord } from './types';

interface DiscordTileProps {
  data: LiveDiscord | null | undefined;
  loading: boolean;
  /** Unused; kept so every tile takes the same props. */
  active?: boolean;
  className?: string;
}

export function DiscordTile({ data, loading, className }: DiscordTileProps) {
  const status = data ? DISCORD_STATUS[data.status] : null;

  return (
    <LiveTile
      label="Discord"
      icon={<BrandGlyph icon={siDiscord} className="size-3.5" />}
      className={className}
    >
      {loading ? (
        <TileSkeleton />
      ) : !data || !status ? (
        <TileUnavailable what="Discord" />
      ) : (
        <div className="mt-auto flex items-center gap-3">
          <span aria-hidden className={cn('size-2.5 shrink-0 rounded-full', status.dot)} />
          <div className="flex min-w-0 flex-col gap-0.5">
            <p className="font-ui text-base font-semibold">{status.label}</p>
            <p className="truncate text-xs text-muted-foreground">
              {data.activity ? (
                <>
                  {data.activity.verb}{' '}
                  <span className="text-foreground/85">{data.activity.name}</span>
                </>
              ) : (
                'No activity'
              )}
            </p>
          </div>
        </div>
      )}
    </LiveTile>
  );
}
