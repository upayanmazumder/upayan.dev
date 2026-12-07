import type { ReactNode } from 'react';

import { cn } from '@/lib/utils';

interface SectionProps {
  id: string;
  title?: string;
  lead?: string;
  /** Accessible name when there is no visible title. */
  label?: string;
  className?: string;
  children: ReactNode;
}

/**
 * Full-width ruled home section: a horizontal hairline on top, vertical hairlines around the column.
 * On large screens the heading sits in a sticky left rail and the content fills the rest.
 */
export function Section({ id, title, lead, label, className, children }: SectionProps) {
  return (
    <section
      id={id}
      aria-labelledby={title ? `${id}-title` : undefined}
      aria-label={title ? undefined : label}
      className={cn('border-t border-line', className)}
    >
      <div className="column py-10 md:border-x md:border-line md:py-12 lg:grid lg:grid-cols-[13rem_minmax(0,1fr)] lg:gap-x-12 lg:py-16">
        {title ? (
          <header className="mb-6 lg:sticky lg:top-24 lg:mb-0 lg:self-start">
            <h2 id={`${id}-title`} className="text-xl font-semibold tracking-tight">
              {title}
            </h2>
            {lead ? <p className="mt-1 text-sm text-muted-foreground">{lead}</p> : null}
          </header>
        ) : null}
        <div className="min-w-0 lg:col-start-2">{children}</div>
      </div>
    </section>
  );
}
