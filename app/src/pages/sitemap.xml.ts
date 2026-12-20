import type { APIRoute } from 'astro';

import { GET as sitemap } from '@/server/sitemap';

export const GET: APIRoute = () => sitemap();
