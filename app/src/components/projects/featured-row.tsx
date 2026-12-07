import Link from 'next/link';

import { Logo } from '@/components/ui/brand-icon';
import type { FeaturedProject } from '@/data/types';
import { formatPeriod } from '@/utils';

import { MetricRow } from './metric-row';
import { LinkGlyph, SmartLink } from './project-link';
import { TagChips } from './tag-chips';

/** Featured project row; the title link covers the row and the icon links sit above it. */
export function FeaturedRow({ project }: { project: FeaturedProject }) {
  return (
    <li
      data-hover-scope
      className="relative flex flex-col gap-4 border-b border-line py-6 first:pt-0 last:border-b-0 last:pb-0 sm:flex-row sm:gap-5"
    >
      <Logo src={project.image} name={project.name} size={44} className="size-11" />
      <div className="flex min-w-0 flex-1 flex-col gap-2">
        <p className="font-mono text-xs text-muted-foreground">
          {[project.org, project.role].filter(Boolean).join(' · ')}
        </p>
        <h3 className="text-lg font-semibold">
          <Link
            href={`/projects/${project.slug}`}
            className="after:absolute after:inset-0 after:rounded-md focus-visible:outline-none focus-visible:after:outline-2 focus-visible:after:outline-tint"
          >
            {project.name}
          </Link>
        </h3>
        <p className="text-sm text-muted-foreground">{project.summary}</p>
        <TagChips items={project.stack} size="xs" />
        {project.links.length > 0 ? (
          <ul className="relative z-10 flex items-center gap-1">
            {project.links.map(link => (
              <li key={link.href}>
                <SmartLink
                  href={link.href}
                  aria-label={`${project.name}: ${link.label}`}
                  title={link.label}
                  className="flex size-7 items-center justify-center rounded-md text-muted-foreground transition-colors hover:text-foreground focus-visible:text-foreground"
                >
                  <LinkGlyph href={link.href} className="size-3.5" />
                </SmartLink>
              </li>
            ))}
          </ul>
        ) : null}
      </div>
      <div className="sm:w-36 sm:shrink-0">
        {project.metrics.length ? (
          <MetricRow metrics={project.metrics} size="sm" />
        ) : (
          <p className="font-mono text-xs text-muted-foreground sm:text-right">
            {formatPeriod(project.period.start, project.period.end)}
          </p>
        )}
      </div>
    </li>
  );
}
