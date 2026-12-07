import Link from 'next/link';
import { ArrowRight } from 'lucide-react';

import { Section } from '@/components/shell/section';
import { certificates } from '@/data/certificates';

const groups = [...new Set(certificates.map(c => c.group))];

const pages = [
  {
    href: '/certificates',
    title: 'Certificates',
    sub: `${certificates.length} certificates from ${groups.slice(0, 3).join(', ')} and more`,
  },
  {
    href: '/devjourney',
    title: 'DevJourney',
    sub: 'Every piece of code I wrote while learning, browsable here.',
  },
];

export function MorePages() {
  return (
    <Section id="pages" title="Certificates & DevJourney">
      <div className="grid gap-3 sm:grid-cols-2">
        {pages.map(page => (
          <Link
            key={page.href}
            href={page.href}
            className="group flex items-start justify-between gap-4 rounded-lg border border-line bg-surface/50 p-4 transition-colors hover:border-line-strong"
          >
            <span className="flex flex-col gap-1">
              <span className="font-ui text-sm font-semibold">{page.title}</span>
              <span className="text-sm text-muted-foreground">{page.sub}</span>
            </span>
            <ArrowRight
              aria-hidden
              className="size-4 shrink-0 text-muted-foreground transition-colors group-hover:text-foreground"
            />
          </Link>
        ))}
      </div>
    </Section>
  );
}
