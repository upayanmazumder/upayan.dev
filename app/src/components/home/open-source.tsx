import { ArrowUpRight } from 'lucide-react';

import { Section } from '@/components/shell/section';
import { Logo } from '@/components/ui/brand-icon';
import { openSource } from '@/data/projects';

import { Contributions } from './contributions';
import { Sponsors } from './sponsors';

export function OpenSource() {
  return (
    <Section
      id="open-source"
      title="Open source"
      lead="Projects I contribute to, and my GitHub activity."
    >
      <ul className="border-t border-line">
        {openSource.map(item => (
          <li key={item.href} className="border-b border-line">
            <a
              href={item.href}
              target="_blank"
              rel="noreferrer"
              className="group flex items-center gap-4 py-4"
            >
              <Logo name={item.name} src={item.icon} size={36} className="size-9" />
              <span className="flex min-w-0 flex-1 flex-col gap-0.5 sm:flex-row sm:items-baseline sm:gap-3">
                <span className="shrink-0 font-ui text-sm font-semibold text-foreground">
                  {item.name}
                </span>
                <span className="text-sm text-muted-foreground">{item.summary}</span>
              </span>
              <ArrowUpRight
                aria-hidden
                className="size-4 shrink-0 text-muted-foreground transition-colors group-hover:text-foreground group-focus-visible:text-foreground"
              />
            </a>
          </li>
        ))}
      </ul>
      <Contributions className="mt-8" />
      <Sponsors className="mt-6" />
    </Section>
  );
}
