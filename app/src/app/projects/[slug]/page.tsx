import type { Metadata } from 'next';
import Link from 'next/link';
import { notFound } from 'next/navigation';
import { ArrowLeft } from 'lucide-react';

import { MetricRow } from '@/components/projects/metric-row';
import { NextProject } from '@/components/projects/next-project';
import { ProjectLinks } from '@/components/projects/project-link';
import { TagChips } from '@/components/projects/tag-chips';
import { Logo } from '@/components/ui/brand-icon';
import { featuredProjects } from '@/data/projects';
import { formatPeriod } from '@/utils';

interface Props {
  params: Promise<{ slug: string }>;
}

export const dynamicParams = false;
// "Present" durations in the period line age daily.
export const revalidate = 86400;

export function generateStaticParams() {
  return featuredProjects.map(({ slug }) => ({ slug }));
}

export async function generateMetadata({ params }: Props): Promise<Metadata> {
  const { slug } = await params;
  const project = featuredProjects.find(p => p.slug === slug);
  if (!project) return {};
  return {
    title: project.name,
    description: project.summary,
    alternates: { canonical: `/projects/${project.slug}` },
    openGraph: { title: project.name, description: project.summary, type: 'article' },
  };
}

export default async function ProjectPage({ params }: Props) {
  const { slug } = await params;
  const index = featuredProjects.findIndex(p => p.slug === slug);
  const project = featuredProjects[index];
  if (!project) notFound();
  const next = featuredProjects[(index + 1) % featuredProjects.length]!;
  const { caseStudy } = project;

  const chapters = [
    { title: 'Problem', body: <p>{caseStudy.problem}</p> },
    {
      title: 'What I built',
      body: (
        <ul className="flex flex-col gap-3">
          {caseStudy.built.map(item => (
            <li key={item} className="flex gap-3">
              <span
                aria-hidden
                className="mt-[0.6em] size-1 shrink-0 rounded-full bg-muted-foreground"
              />
              <span>{item}</span>
            </li>
          ))}
        </ul>
      ),
    },
    { title: 'Outcome', body: <p>{caseStudy.outcome}</p> },
  ];

  return (
    <article className="column pt-12 pb-20 md:pt-16">
      <Link
        href="/#projects"
        className="group inline-flex items-center gap-2 font-ui text-xs font-medium text-muted-foreground transition-colors hover:text-foreground"
      >
        <ArrowLeft
          aria-hidden
          className="size-3.5 transition-transform duration-300 ease-out-expo group-hover:-translate-x-1 group-focus-visible:-translate-x-1"
        />
        All projects
      </Link>

      <header className="mt-10 flex items-start gap-4">
        <Logo src={project.image} name={project.name} size={48} mono={false} className="size-12" />
        <div className="flex min-w-0 flex-col">
          <p className="font-mono text-xs text-muted-foreground">
            {project.org ? <span className="text-foreground/80">{project.org}</span> : null}
            {project.org ? ' · ' : null}
            {formatPeriod(project.period.start, project.period.end)}
          </p>
          <h1 className="text-3xl font-semibold md:text-5xl">{project.name}</h1>
          <p className="mt-3 max-w-prose text-lg text-muted-foreground">{project.summary}</p>
        </div>
      </header>

      <div className="mt-10 grid gap-8 border-y border-line py-8 md:grid-cols-[1fr_auto]">
        {project.metrics.length > 0 ? <MetricRow metrics={project.metrics} size="lg" /> : null}
        <div className="flex flex-col gap-2 md:max-w-60">
          <p className="label">Role</p>
          <p className="font-ui text-base font-medium text-foreground">{project.role}</p>
        </div>
      </div>

      <ol className="mt-4">
        {chapters.map((chapter, i) => (
          <li key={chapter.title} className="border-b border-line py-12">
            <div className="grid gap-4 md:grid-cols-[8rem_1fr] md:gap-8">
              <div className="flex items-baseline gap-3 md:flex-col md:gap-2">
                <span className="font-mono text-xs text-tint">
                  {String(i + 1).padStart(2, '0')}
                </span>
                <h2 className="text-xl font-semibold md:text-2xl">{chapter.title}</h2>
              </div>
              <div className="max-w-prose text-base leading-relaxed text-foreground/85 md:text-lg">
                {chapter.body}
              </div>
            </div>
          </li>
        ))}
      </ol>

      <div className="mt-12 grid gap-8 md:grid-cols-2">
        <div className="flex flex-col gap-3">
          <p className="label">Stack</p>
          <TagChips items={project.stack} />
        </div>
        {project.links.length > 0 ? (
          <div className="flex flex-col gap-3">
            <p className="label">Links</p>
            <ProjectLinks links={project.links} context={project.name} />
          </div>
        ) : null}
      </div>

      {next.slug !== project.slug ? (
        <div className="mt-16">
          <NextProject project={next} />
        </div>
      ) : null}
    </article>
  );
}
