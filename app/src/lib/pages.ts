import { profile } from '@/data/profile';

/** Default description, also used by the home page. */
export const SITE_DESCRIPTION = `${profile.sentence} ${profile.about[2]}`;

/** Social preview cards; each is a prerendered PNG under the page's own path. */
export const OG_IMAGES = {
  home: { path: '/opengraph-image.png', alt: `${profile.name} · ${profile.role}` },
  certificates: {
    path: '/certificates/opengraph-image.png',
    alt: `Certificates earned by ${profile.name}`,
  },
  devjourney: {
    path: '/devjourney/opengraph-image.png',
    alt: `DevJourney: code ${profile.name} wrote while learning`,
  },
  project: (slug: string, name: string) => ({
    path: `/projects/${slug}/opengraph-image.png`,
    alt: `${name}, a project case study by ${profile.name}`,
  }),
};
