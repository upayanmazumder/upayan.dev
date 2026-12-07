import Link from 'next/link';
import { ArrowRight } from 'lucide-react';

import { Logo } from '@/components/ui/brand-icon';
import type { FeaturedProject } from '@/data/types';

/** Footer card linking to the next case study. */
export function NextProject({ project }: { project: FeaturedProject }) {
  return (
    <Link
      href={`/projects/${project.slug}`}
      className="group flex items-center gap-4 rounded-lg border border-line p-5 transition-colors hover:border-line-strong"
    >
      <Logo src={project.image} name={project.name} size={40} className="size-10" />
      <div className="flex min-w-0 flex-1 flex-col gap-1">
        <p className="label">Next project</p>
        <p className="text-lg font-semibold">{project.name}</p>
        <p className="text-sm text-muted-foreground">{project.summary}</p>
      </div>
      <ArrowRight
        aria-hidden
        className="size-5 shrink-0 text-muted-foreground transition-colors group-hover:text-foreground"
      />
    </Link>
  );
}
