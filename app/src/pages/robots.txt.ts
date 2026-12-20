import type { APIRoute } from 'astro';

import { GET as robots } from '@/server/robots';

export const GET: APIRoute = () => robots();
