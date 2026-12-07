import { ArrowUpRight } from 'lucide-react';

import { primarySocials } from '@/data/profile';
import { cn } from '@/lib/utils';

import { describeDay, LEVEL_CLASS } from './_top/contributions/calendar';
import { fetchContributions } from './_top/contributions/fetch-contributions';
import { ContributionCalendar } from './contribution-widgets';

const github = primarySocials.find(social => social.id === 'github');

/** GitHub contributions over the last 12 months as a heatmap. */
export async function Contributions({ className }: { className?: string }) {
  const calendar = await fetchContributions();

  const handle = github ? (
    <a
      href={github.href}
      target="_blank"
      rel="noreferrer"
      className="inline-flex shrink-0 items-center gap-1 font-mono text-xs text-muted-foreground transition-colors hover:text-foreground focus-visible:text-foreground"
    >
      {github.handle ?? 'GitHub'}
      <ArrowUpRight aria-hidden className="size-3" />
    </a>
  ) : null;

  if (!calendar) {
    return (
      <div className={cn('flex items-baseline justify-between gap-4', className)}>
        <p className="text-sm text-muted-foreground">GitHub activity is unavailable right now.</p>
        {handle}
      </div>
    );
  }

  return (
    <div className={cn('flex flex-col gap-3', className)}>
      <div className="flex items-baseline justify-between gap-4">
        <p className="text-sm text-muted-foreground">
          <span className="font-mono text-foreground">
            {calendar.total.toLocaleString('en-US')}
          </span>{' '}
          contributions in the last 12 months
        </p>
        {handle}
      </div>
      <ContributionCalendar weeks={calendar.weeks} />
      <noscript className="hidden [@media(scripting:none)]:block">
        <details>
          <summary>Daily contributions</summary>
          <p>
            {calendar.weeks
              .flatMap(week => week.days)
              .map(describeDay)
              .join('; ')}
          </p>
        </details>
      </noscript>
      <div
        aria-hidden
        className="flex items-center justify-end gap-1 font-mono text-xs text-muted-foreground"
      >
        <span className="mr-1">Less</span>
        {LEVEL_CLASS.map(level => (
          <span key={level} className={`size-2.5 rounded-[2px] ${level}`} />
        ))}
        <span className="ml-1">More</span>
      </div>
    </div>
  );
}
