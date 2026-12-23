import type { APIRoute } from 'astro';

import { renderOgImage } from '@/lib/og';
import { CertificatesCard } from '@/server/og-cards';

export const GET: APIRoute = () => renderOgImage(CertificatesCard());
