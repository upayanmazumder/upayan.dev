import type { APIRoute } from 'astro';

import { GET as live } from '@/server/live';

// Live data: never prerendered, and excluded from ISR in astro.config.mjs. The response sets its own
// short shared cache.
export const prerender = false;

export const GET: APIRoute = ({ request }) => live(request);
