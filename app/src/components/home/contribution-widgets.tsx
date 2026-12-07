'use client';

import { lazy } from 'react';

import type { Day } from './_top/contributions/calendar';
import { NearWidget } from './near-widget';

const Heatmap = lazy(() =>
  import('./_top/contributions/heatmap').then(module => ({ default: module.Heatmap }))
);

/** Deferred contribution calendar heatmap loaded near the viewport. */
export function ContributionCalendar({ weeks }: { weeks: { days: Day[] }[] }) {
  return (
    <NearWidget
      className="min-h-[129px]"
      fallback={
        <div
          role="img"
          aria-label="Contribution calendar. Daily activity is available on GitHub."
          className="h-[129px] rounded-md border border-line bg-surface-2/40"
        />
      }
    >
      <Heatmap weeks={weeks} />
    </NearWidget>
  );
}
