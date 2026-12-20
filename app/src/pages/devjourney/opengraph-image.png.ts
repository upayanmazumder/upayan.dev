import type { APIRoute } from 'astro';

import { renderOgImage } from '@/lib/og';
import { DevJourneyCard } from '@/server/og-cards';

// Prerendered at build time, unlike the DevJourney pages around it.
export const prerender = true;

export const GET: APIRoute = () => renderOgImage(DevJourneyCard());
