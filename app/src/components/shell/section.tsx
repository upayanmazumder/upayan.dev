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

/** Full-width ruled home section: a horizontal hairline on top, vertical hairlines around the column. */
export function Section({ id, title, lead, label, className, children }: SectionProps) {
  return (
    <section
      id={id}
      aria-labelledby={title ? `${id}-title` : undefined}
      aria-label={title ? undefined : label}
      className={cn('border-t border-line', className)}
    >
      <div className="column py-10 md:border-x md:border-line md:py-12">
        {title ? (
          <header className="mb-6">
            <h2 id={`${id}-title`} className="text-xl font-semibold tracking-tight">
              {title}
            </h2>
            {lead ? <p className="mt-1 text-sm text-muted-foreground">{lead}</p> : null}
          </header>
        ) : null}
        {children}
      </div>
    </section>
  );
}
