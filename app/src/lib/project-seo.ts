import type { FeaturedProject } from '@/data/types';

import {
  absoluteUrl,
  breadcrumbNode,
  canonicalUrl,
  PERSON_ID,
  ref,
  webPageNode,
  type JsonLd,
} from './seo';

const isRepository = (href: string) => /^https:\/\/github\.com\/[^/]+\/[^/]+/.test(href);

/** Case-study page: the work as a CreativeWork, its repositories as source code, and breadcrumbs. */
export function projectJsonLd(project: FeaturedProject, image: string): JsonLd[] {
  const path = `/projects/${project.slug}`;
  const url = canonicalUrl(path);
  const repositories = project.links.filter(link => isRepository(link.href));
  const work: JsonLd = {
    '@type': 'CreativeWork',
    '@id': `${url}#work`,
    name: project.name,
    headline: project.name,
    description: project.summary,
    abstract: project.caseStudy.problem,
    url,
    image: absoluteUrl(image),
    author: ref(PERSON_ID()),
    creator: ref(PERSON_ID()),
    dateCreated: project.period.start,
    keywords: project.stack.join(', '),
    ...(project.org ? { sourceOrganization: { '@type': 'Organization', name: project.org } } : {}),
    ...(repositories.length
      ? {
          hasPart: repositories.map(link => ({
            '@type': 'SoftwareSourceCode',
            name: `${project.name} ${link.label.toLowerCase()}`,
            codeRepository: link.href,
            author: ref(PERSON_ID()),
          })),
        }
      : {}),
  };
  const sites = project.links.filter(link => !isRepository(link.href)).map(link => link.href);
  if (sites.length) work.sameAs = sites;
  return [
    webPageNode({
      type: 'ItemPage',
      path,
      title: project.name,
      description: project.summary,
      image,
      extra: { mainEntity: ref(`${url}#work`), breadcrumb: ref(`${url}#breadcrumb`) },
    }),
    work,
    breadcrumbNode(path, [
      { name: 'Home', path: '/' },
      { name: 'Projects', path: '/#projects' },
      { name: project.name, path },
    ]),
  ];
}
