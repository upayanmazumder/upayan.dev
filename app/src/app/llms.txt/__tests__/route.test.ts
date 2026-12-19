import { describe, expect, it } from 'vitest';

import { featuredProjects } from '@/data/projects';

import { GET } from '../route';

describe('GET /llms.txt', () => {
  it('serves plain text with a title and every featured project link', async () => {
    const response = GET();
    const body = await response.text();
    expect(response.headers.get('Content-Type')).toBe('text/plain; charset=utf-8');
    expect(body.startsWith('# Upayan Mazumder\n')).toBe(true);
    for (const project of featuredProjects) {
      expect(body).toContain(`/projects/${project.slug}): ${project.summary}`);
    }
    expect(body).toContain('present)');
  });
});
