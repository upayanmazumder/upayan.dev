// @ts-check
import { defineConfig, fontProviders } from 'astro/config';
import react from '@astrojs/react';
import vercel from '@astrojs/vercel';
import tailwindcss from '@tailwindcss/vite';

/** Widths Vercel Image Optimization may resize to. `src/lib/images.ts` picks from the same list. */
import { IMAGE_WIDTHS } from './src/lib/image-widths.mjs';

const site = process.env.SITE_URL || 'https://upayan.dev';

/** A self-hosted font file from an installed Fontsource package. */
const fontsource = (/** @type {string} */ file) => `./node_modules/${file}`;

export default defineConfig({
  site,
  // Pages are prerendered unless they opt out with `export const prerender = false`.
  output: 'static',
  trailingSlash: 'never',
  build: { format: 'file' },
  adapter: vercel({
    // Same Vercel Image Optimization endpoint that next/image used, so public/ stays the image source.
    imagesConfig: {
      sizes: IMAGE_WIDTHS,
      formats: ['image/avif', 'image/webp'],
      domains: [],
    },
    // Only the home page renders on demand with a cache, because its GitHub data changes between deploys.
    isr: { expiration: 3600, exclude: [/^\/api\//, /^\/devjourney(?:\/.*)?$/, /^\/p\/.*/] },
  }),
  integrations: [react({ compiler: true })],
  vite: { plugins: [tailwindcss()] },
  prefetch: { prefetchAll: false, defaultStrategy: 'hover' },
  // Routes from the previous site that no longer exist. `/p/*` is `src/pages/p/[...path].ts`, because a
  // config redirect cannot drop its path into a `#projects` destination.
  redirects: {
    '/p': { status: 308, destination: '/#projects' },
    '/contact': { status: 308, destination: '/#contact' },
  },
  fonts: [
    {
      provider: fontProviders.local(),
      name: 'Montserrat Alternates',
      cssVariable: '--font-montserrat-alternates',
      fallbacks: ['sans-serif'],
      options: {
        variants: [
          {
            weight: 600,
            style: 'normal',
            src: [
              fontsource(
                '@fontsource/montserrat-alternates/files/montserrat-alternates-latin-600-normal.woff2'
              ),
            ],
          },
          {
            weight: 700,
            style: 'normal',
            src: [
              fontsource(
                '@fontsource/montserrat-alternates/files/montserrat-alternates-latin-700-normal.woff2'
              ),
            ],
          },
        ],
      },
    },
    {
      provider: fontProviders.local(),
      name: 'Montserrat',
      cssVariable: '--font-montserrat',
      fallbacks: ['sans-serif'],
      options: {
        variants: [
          {
            weight: '100 900',
            style: 'normal',
            src: [
              fontsource(
                '@fontsource-variable/montserrat/files/montserrat-latin-wght-normal.woff2'
              ),
            ],
          },
        ],
      },
    },
    {
      provider: fontProviders.local(),
      name: 'Red Hat Display',
      cssVariable: '--font-red-hat-display',
      fallbacks: ['sans-serif'],
      options: {
        variants: [
          {
            weight: '300 900',
            style: 'normal',
            src: [
              fontsource(
                '@fontsource-variable/red-hat-display/files/red-hat-display-latin-wght-normal.woff2'
              ),
            ],
          },
        ],
      },
    },
    {
      provider: fontProviders.local(),
      name: 'Red Hat Mono',
      cssVariable: '--font-red-hat-mono',
      fallbacks: ['monospace'],
      options: {
        variants: [
          {
            weight: '300 700',
            style: 'normal',
            src: [
              fontsource(
                '@fontsource-variable/red-hat-mono/files/red-hat-mono-latin-wght-normal.woff2'
              ),
            ],
          },
        ],
      },
    },
  ],
});
