import type { Metric } from '@/data/types';
import { cn } from '@/lib/utils';

/** A metric's number with en-US grouping and its tinted suffix. */
export function MetricValue({ metric }: { metric: Metric }) {
  return (
    <>
      {metric.value.toLocaleString('en-US')}
      {metric.suffix ? <span className="text-tint">{metric.suffix}</span> : null}
    </>
  );
}

/** Mono numbers with labels. Renders nothing without metrics. */
export function MetricRow({ metrics, size }: { metrics: Metric[]; size: 'sm' | 'lg' }) {
  if (metrics.length === 0) return null;
  return (
    <dl
      className={
        size === 'sm' ? 'flex flex-col gap-3 sm:items-end' : 'flex flex-wrap gap-x-12 gap-y-6'
      }
    >
      {metrics.map(metric => (
        <div
          key={metric.label}
          className={cn('flex flex-col gap-1', size === 'sm' && 'sm:items-end')}
        >
          <dt className="order-2 text-xs text-muted-foreground">{metric.label}</dt>
          <dd
            className={cn(
              'order-1 font-mono text-foreground tabular-nums',
              size === 'sm' ? 'text-xl' : 'text-4xl'
            )}
          >
            <MetricValue metric={metric} />
          </dd>
        </div>
      ))}
    </dl>
  );
}
