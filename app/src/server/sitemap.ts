import { featuredProjects } from '@/data/projects';
import { env } from '@/env';

interface Entry {
  path: string;
  changefreq: 'weekly' | 'monthly';
  priority: number;
}

/** The same pages, frequencies, and priorities as the Next.js sitemap. */
export function sitemapEntries(): Entry[] {
  return [
    { path: '', changefreq: 'weekly', priority: 1 },
    ...featuredProjects.map(project => ({
      path: `/projects/${project.slug}`,
      changefreq: 'monthly' as const,
      priority: 0.8,
    })),
    { path: '/certificates', changefreq: 'monthly', priority: 0.5 },
    { path: '/devjourney', changefreq: 'monthly', priority: 0.4 },
  ];
}

export function GET(): Response {
  const urls = sitemapEntries().map(
    entry =>
      `<url>\n<loc>${env.SITE_URL}${entry.path}</loc>\n<changefreq>${entry.changefreq}</changefreq>\n<priority>${entry.priority}</priority>\n</url>`
  );
  const body = `<?xml version="1.0" encoding="UTF-8"?>\n<urlset xmlns="http://www.sitemaps.org/schemas/sitemap/0.9">\n${urls.join('\n')}\n</urlset>\n`;
  return new Response(body, { headers: { 'Content-Type': 'application/xml' } });
}
