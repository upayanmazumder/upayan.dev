import type { APIRoute } from 'astro';

import { renderOgImage } from '@/lib/og';
import { HomeCard } from '@/server/og-cards';

export const GET: APIRoute = () => renderOgImage(HomeCard());
