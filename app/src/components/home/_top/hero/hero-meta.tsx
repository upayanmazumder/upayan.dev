'use client';

import { Copy, MapPin } from 'lucide-react';

import { profile } from '@/data/profile';
import { useCopyEmail } from '@/hooks/use-copy-email';
import { useLocalTime } from '@/hooks/use-local-time';
import { cn } from '@/lib/utils';

/** Location with live IST clock and a copy-email action. */
export function HeroMeta({ className }: { className?: string }) {
  const time = useLocalTime();
  const copyEmail = useCopyEmail();

  return (
    <div
      className={cn(
        'flex flex-wrap items-center gap-x-3 gap-y-2 font-mono text-xs text-muted-foreground',
        className
      )}
    >
      <span className="inline-flex items-center gap-1.5">
        <MapPin aria-hidden className="size-3.5" />
        {profile.location}
        <span className="tabular-nums" suppressHydrationWarning>
          {time ? `${time} IST` : 'IST'}
        </span>
      </span>
      <span aria-hidden>·</span>
      <button
        type="button"
        onClick={copyEmail}
        aria-label={`Copy email ${profile.email}`}
        className="inline-flex items-center gap-1.5 transition-colors hover:text-foreground focus-visible:text-foreground"
      >
        <Copy aria-hidden className="size-3.5" />
        {profile.email}
      </button>
    </div>
  );
}
