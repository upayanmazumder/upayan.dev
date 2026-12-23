import { MapPin } from 'lucide-react';

import { profile } from '@/data/profile';
import { useLocalTime } from '@/hooks/use-local-time';
import { cn } from '@/lib/utils';

/** Location with live IST clock. */
export function HeroMeta({ className }: { className?: string }) {
  const time = useLocalTime();

  return (
    <p
      className={cn('flex items-center gap-1.5 font-mono text-xs text-muted-foreground', className)}
    >
      <MapPin aria-hidden className="size-3.5" />
      {profile.location}
      <span className="tabular-nums" suppressHydrationWarning>
        {time ? `${time} IST` : 'IST'}
      </span>
    </p>
  );
}
