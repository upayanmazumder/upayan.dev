import type { APIRoute } from 'astro';

import { GET as llms } from '@/server/llms';

export const GET: APIRoute = () => llms();
