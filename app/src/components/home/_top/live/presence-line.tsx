'use client';

import { Fragment, useRef, type ReactNode } from 'react';

import { useActive } from '@/hooks/use-active';
import { cn } from '@/lib/utils';

import { DISCORD_STATUS } from './discord-status';
import { useLive } from './use-live';
import { ZED_ACTIVITY_LABELS } from './zed-labels';

/** One-line live summary under the hero: Discord status, the playing track, the open file. */
export function PresenceLine({ className }: { className?: string }) {
  const ref = useRef<HTMLParagraphElement>(null);
  const near = useActive(ref, '100% 0px');
  const { data } = useLive(near);

  const segments: { key: string; node: ReactNode }[] = [];
  if (data?.discord) {
    const status = DISCORD_STATUS[data.discord.status];
    segments.push({
      key: 'discord',
      node: (
        <span className="inline-flex items-center gap-1.5">
          <span aria-hidden className={cn('size-1.5 rounded-full', status.dot)} />
          {status.label}
        </span>
      ),
    });
  }
  if (data?.spotify?.state === 'playing') {
    const { title, artists } = data.spotify.track;
    segments.push({
      key: 'spotify',
      node: (
        <span className="max-w-[18rem] truncate">
          Listening to {title}
          {artists[0] ? ` — ${artists[0]}` : ''}
        </span>
      ),
    });
  }
  const pc = data?.pc;
  if (pc?.zed?.active) {
    segments.push({
      key: 'zed',
      node: (
        <span className="truncate">
          {Object.hasOwn(ZED_ACTIVITY_LABELS, pc.zed.file) ? pc.zed.file : `Editing ${pc.zed.file}`}
        </span>
      ),
    });
  }

  return (
    <p
      ref={ref}
      className={cn(
        'flex min-h-5 flex-wrap items-center gap-x-2 gap-y-1 font-mono text-xs text-muted-foreground',
        className
      )}
    >
      {segments.map((segment, i) => (
        <Fragment key={segment.key}>
          {i > 0 ? <span aria-hidden>·</span> : null}
          {segment.node}
        </Fragment>
      ))}
      {segments.length ? <span aria-hidden>·</span> : null}
      <a href="#now" className="underline-offset-4 hover:text-foreground hover:underline">
        {segments.length ? 'more ↓' : 'Live status ↓'}
      </a>
    </p>
  );
}
