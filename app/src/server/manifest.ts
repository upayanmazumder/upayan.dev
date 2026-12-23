import { profile } from '@/data/profile';

const iconSizes = [48, 72, 96, 144, 192, 256, 384, 512];

export function webManifest() {
  return {
    name: profile.name,
    short_name: profile.firstName,
    description: profile.sentence,
    start_url: '/',
    display: 'standalone',
    background_color: '#0a0a0a',
    theme_color: '#0a0a0a',
    icons: [
      ...iconSizes.map(size => ({
        src: `/icons/icon-${size}x${size}.webp`,
        sizes: `${size}x${size}`,
        type: 'image/webp',
      })),
      {
        src: '/icons/icon-512x512.webp',
        sizes: '512x512',
        type: 'image/webp',
        purpose: 'maskable',
      },
    ],
  };
}

export function GET(): Response {
  return Response.json(webManifest(), {
    headers: { 'Content-Type': 'application/manifest+json' },
  });
}
