import type { APIRoute } from 'astro';

import { GET as manifest } from '@/server/manifest';

export const GET: APIRoute = () => manifest();
