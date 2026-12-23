import type { APIRoute, GetStaticPaths } from 'astro';

import { featuredProjects } from '@/data/projects';
import type { FeaturedProject } from '@/data/types';
import { renderOgImage } from '@/lib/og';
import { ProjectCard } from '@/server/og-cards';

export const getStaticPaths = (() =>
  featuredProjects.map(project => ({
    params: { slug: project.slug },
    props: { project },
  }))) satisfies GetStaticPaths;

export const GET: APIRoute = ({ props }) =>
  renderOgImage(ProjectCard({ project: (props as { project: FeaturedProject }).project }));
