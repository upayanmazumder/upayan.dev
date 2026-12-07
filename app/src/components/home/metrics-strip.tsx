import { MetricValue } from '@/components/projects/metric-row';
import { heroMetrics } from '@/data/profile';
import type { Metric } from '@/data/types';
import { cn } from '@/lib/utils';

import { fetchContributions } from './_top/contributions/fetch-contributions';

/** Headline numbers under the hero, plus GitHub contributions when the API has them. */
export async function MetricsStrip() {
  const calendar = await fetchContributions();
  const cells: Metric[] = calendar
    ? [...heroMetrics, { value: calendar.total, label: 'GitHub contributions, last 12 months' }]
    : heroMetrics;

  return (
    <section aria-label="Impact" className="border-t border-line">
      <dl
        className={cn(
          'column grid grid-cols-2 px-0 md:border-x md:border-line',
          cells.length === 4 ? 'md:grid-cols-4' : 'md:grid-cols-3'
        )}
      >
        {cells.map(metric => (
          <div
            key={metric.label}
            // Mobile: 2-up grid, ruled between columns and under the first row. md+: one row, ruled
            // between cells; the column's own border closes the last one.
            className="flex flex-col gap-1 border-line px-5 py-5 md:border-r md:last:border-r-0 max-md:[&:nth-child(-n+2)]:border-b max-md:[&:nth-child(odd):not(:last-child)]:border-r"
          >
            <dt className="order-2 text-xs text-muted-foreground">{metric.label}</dt>
            <dd className="order-1 font-mono text-2xl text-foreground">
              <MetricValue metric={metric} />
            </dd>
          </div>
        ))}
      </dl>
    </section>
  );
}
