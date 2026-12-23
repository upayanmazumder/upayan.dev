import { describe, expect, it } from 'vitest';

import { featuredProjects } from '@/data/projects';

import { GET as manifest } from '../manifest';
import { GET as robots } from '../robots';
import { GET as sitemap } from '../sitemap';

describe('metadata routes', () => {
  it('robots.txt keeps the API out of crawls and points at the sitemap', async () => {
    const body = await robots().text();
    expect(body).toContain('User-Agent: *\nAllow: /\nDisallow: /api/');
    expect(body).toContain('Sitemap: https://upayan.dev/sitemap.xml');
  });

  it('sitemap.xml lists the home page, every case study, certificates, and DevJourney', async () => {
    const response = sitemap();
    expect(response.headers.get('Content-Type')).toBe('application/xml');
    const locations = [...(await response.text()).matchAll(/<loc>(.*?)<\/loc>/g)].map(m => m[1]);
    expect(locations).toEqual([
      'https://upayan.dev',
      ...featuredProjects.map(project => `https://upayan.dev/projects/${project.slug}`),
      'https://upayan.dev/certificates',
      'https://upayan.dev/devjourney',
    ]);
  });

  it('the web manifest names the site and ships a maskable icon', async () => {
    const response = manifest();
    expect(response.headers.get('Content-Type')).toBe('application/manifest+json');
    const body = await response.json();
    expect(body.name).toBe('Upayan Mazumder');
    expect(body.icons.some((icon: { purpose?: string }) => icon.purpose === 'maskable')).toBe(true);
  });
});
