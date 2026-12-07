import Image from 'next/image';
import { ArrowUpRight, Heart } from 'lucide-react';

import { profile } from '@/data/profile';
import { sponsors } from '@/data/site';
import { cn } from '@/lib/utils';

/** People who sponsor the work, and a link to sponsor it. */
export function Sponsors({ className }: { className?: string }) {
  return (
    <div className={cn('flex flex-wrap items-center gap-x-4 gap-y-2 text-sm', className)}>
      <span className="label">Sponsors</span>
      {sponsors.map(s => {
        const body = (
          <>
            <Image
              data-mono
              src={encodeURI(s.logo)}
              alt=""
              width={20}
              height={20}
              className="size-5 rounded-full object-cover"
            />
            {s.name}
            <span className="font-mono text-xs text-muted-foreground">{s.handle}</span>
          </>
        );
        return s.href ? (
          <a
            key={s.handle}
            data-hover-scope
            href={s.href}
            target="_blank"
            rel="noreferrer"
            className="inline-flex items-center gap-2 transition-colors hover:text-foreground focus-visible:text-foreground"
          >
            {body}
          </a>
        ) : (
          <span key={s.handle} data-hover-scope className="inline-flex items-center gap-2">
            {body}
          </span>
        );
      })}
      <a
        href={profile.githubSponsors}
        target="_blank"
        rel="noreferrer"
        className="ml-auto inline-flex items-center gap-1 font-ui text-xs text-muted-foreground transition-colors hover:text-foreground"
      >
        <Heart aria-hidden className="size-3.5" />
        Sponsor me
        <ArrowUpRight aria-hidden className="size-3" />
      </a>
    </div>
  );
}
