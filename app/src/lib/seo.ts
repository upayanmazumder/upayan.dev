import { communities, work } from '@/data/experience';
import { otherSocials, primarySocials, profile } from '@/data/profile';
import { stack } from '@/data/stack';
import { env } from '@/env';

/** Absolute URL on the canonical origin. */
export const absoluteUrl = (path: string) => new URL(path, env.SITE_URL).toString();

/** Canonical URL of a site path; the home page keeps its trailing slash, other paths have none. */
export const canonicalUrl = (path: string) =>
  absoluteUrl(path === '/' ? '/' : path.replace(/\/+$/, ''));

export type JsonLd = Record<string, unknown>;

/** JSON-LD must be raw JSON; `<` is escaped so data can never close the script tag. */
export const serializeJsonLd = (graph: JsonLd[]) =>
  JSON.stringify({ '@context': 'https://schema.org', '@graph': graph }).replace(/</g, '\\u003c');

export const PERSON_ID = () => absoluteUrl('/#person');
export const WEBSITE_ID = () => absoluteUrl('/#website');

const ref = (id: string) => ({ '@id': id });

export function personNode(): JsonLd {
  return {
    '@type': 'Person',
    '@id': PERSON_ID(),
    name: profile.name,
    givenName: profile.firstName,
    url: absoluteUrl('/'),
    image: absoluteUrl(profile.photo),
    email: `mailto:${profile.email}`,
    jobTitle: profile.role,
    worksFor: work
      .filter(org => org.roles.some(role => role.end === null))
      .map(org => ({ '@type': 'Organization', name: org.name })),
    description: profile.sentence,
    address: { '@type': 'PostalAddress', addressCountry: 'IN' },
    alumniOf: [
      { '@type': 'CollegeOrUniversity', name: 'Vellore Institute of Technology' },
      { '@type': 'CollegeOrUniversity', name: 'Indian Institute of Technology Madras' },
    ],
    memberOf: communities.map(org => ({ '@type': 'Organization', name: org.name })),
    knowsAbout: stack.flatMap(group => group.items.map(item => item.name)),
    sameAs: [...primarySocials, ...otherSocials].map(social => social.href),
  };
}

export function websiteNode(description: string): JsonLd {
  return {
    '@type': 'WebSite',
    '@id': WEBSITE_ID(),
    url: absoluteUrl('/'),
    name: profile.name,
    description,
    inLanguage: 'en',
    author: ref(PERSON_ID()),
    publisher: ref(PERSON_ID()),
  };
}

/** A page of the site; `type` is a schema.org WebPage subtype such as `ProfilePage`. */
export function webPageNode({
  type = 'WebPage',
  path,
  title,
  description,
  image,
  extra,
}: {
  type?: 'WebPage' | 'ProfilePage' | 'CollectionPage' | 'ItemPage';
  path: string;
  title: string;
  description: string;
  image: string;
  extra?: JsonLd;
}): JsonLd {
  const url = canonicalUrl(path);
  return {
    '@type': type,
    '@id': `${url}#webpage`,
    url,
    name: title,
    description,
    inLanguage: 'en',
    isPartOf: ref(WEBSITE_ID()),
    primaryImageOfPage: { '@type': 'ImageObject', url: absoluteUrl(image) },
    ...extra,
  };
}

/** Breadcrumb trail; the last item is the current page. */
export function breadcrumbNode(path: string, items: { name: string; path: string }[]): JsonLd {
  return {
    '@type': 'BreadcrumbList',
    '@id': `${canonicalUrl(path)}#breadcrumb`,
    itemListElement: items.map((item, index) => ({
      '@type': 'ListItem',
      position: index + 1,
      name: item.name,
      item: canonicalUrl(item.path),
    })),
  };
}

export { ref };
