import {
  siAnsible,
  siArgo,
  siAstro,
  siCloudflare,
  siDiscord,
  siDocker,
  siDrizzle,
  siExpress,
  siFacebook,
  siFastapi,
  siFfmpeg,
  siFirebase,
  siFlask,
  siGhost,
  siGit,
  siGithub,
  siGithubactions,
  siGo,
  siGrafana,
  siGravatar,
  siGsap,
  siHelm,
  siInstagram,
  siKaggle,
  siKubernetes,
  siLangchain,
  siLanggraph,
  siLeetcode,
  siLinux,
  siLivekit,
  siMinio,
  siModelcontextprotocol,
  siMongodb,
  siNextdotjs,
  siNodedotjs,
  siOpenapiinitiative,
  siOpentelemetry,
  siPostgresql,
  siPrometheus,
  siPytest,
  siPython,
  siRazorpay,
  siReact,
  siRedis,
  siRust,
  siSearxng,
  siSpotify,
  siSqlalchemy,
  siSqlite,
  siTailwindcss,
  siTanstack,
  siTerraform,
  siTokio,
  siTraefikproxy,
  siTypescript,
  siVitest,
  siVuedotjs,
  siYoutube,
  siZedindustries,
} from 'simple-icons';

import { readable } from './brand-color';

// Named imports only: `import * as` from simple-icons ships every icon (about 2 MB) to the browser.
const simple = {
  siYoutube,
  siVuedotjs,
  siVitest,
  siTokio,
  siTanstack,
  siSqlalchemy,
  siSearxng,
  siRazorpay,
  siPytest,
  siOpenapiinitiative,
  siModelcontextprotocol,
  siLivekit,
  siLanggraph,
  siLangchain,
  siHelm,
  siGhost,
  siFlask,
  siFfmpeg,
  siDrizzle,
  siAstro,
  siAnsible,
  siArgo,
  siCloudflare,
  siDiscord,
  siDocker,
  siExpress,
  siFacebook,
  siFastapi,
  siFirebase,
  siGit,
  siGithub,
  siGithubactions,
  siGo,
  siGrafana,
  siGravatar,
  siGsap,
  siInstagram,
  siKaggle,
  siKubernetes,
  siLeetcode,
  siLinux,
  siMinio,
  siMongodb,
  siNextdotjs,
  siNodedotjs,
  siOpentelemetry,
  siPostgresql,
  siPrometheus,
  siPython,
  siReact,
  siRedis,
  siRust,
  siSpotify,
  siSqlite,
  siTailwindcss,
  siTerraform,
  siTraefikproxy,
  siTypescript,
  siZedindustries,
};

export interface GlyphBrand {
  path: string;
  /** Defaults to simple-icons' `0 0 24 24`. */
  viewBox?: string;
  /** Hover colour: the brand hex, or the foreground when the hex is too dark to read on the page. */
  color: string;
}

/** Marks too detailed for one glyph path (seals, mascots): a logo file under /public. */
export interface ImageBrand {
  src: string;
}

export type Brand = GlyphBrand | ImageBrand;

/** Brands that simple-icons does not ship. */
const custom: Record<string, Brand> = {
  linkedin: {
    path: 'M20.45 20.45h-3.56v-5.57c0-1.33-.02-3.04-1.85-3.04-1.86 0-2.14 1.45-2.14 2.94v5.67H9.35V9h3.41v1.56h.05c.48-.9 1.64-1.85 3.37-1.85 3.6 0 4.27 2.37 4.27 5.46v6.28zM5.34 7.43a2.06 2.06 0 1 1 0-4.13 2.06 2.06 0 0 1 0 4.13zM7.12 20.45H3.56V9h3.56v11.45zM22.22 0H1.77C.79 0 0 .77 0 1.73v20.54C0 23.23.79 24 1.77 24h20.45c.98 0 1.78-.77 1.78-1.73V1.73C24 .77 23.2 0 22.22 0z',
    color: '#0A66C2',
  },
  microsoft: {
    path: 'M0 0h11.4v11.4H0zM12.6 0H24v11.4H12.6zM0 12.6h11.4V24H0zM12.6 12.6H24V24H12.6z',
    color: '#00A4EF',
  },
  loki: {
    path: 'm40.37 106.4-8.28 1.28 1.28 8.28 8.28-1.27zm29.9-9.39 36.56-5.63-1.28-8.28L69 88.72Zm-14.24-6.29L57.3 99l8.29-1.27-1.28-8.29zm-1.41 21.97-1.28-8.28-8.28 1.27 1.27 8.29zm-23.25-9.7 8.28-1.27-1.27-8.29-8.28 1.28zm76.18-6.92-36.56 5.62 1.28 8.29 36.55-5.63zm-49.52 7.62 1.27 8.28 8.28-1.27-1.27-8.29zM44.34 101l8.28-1.28-1.27-8.28-8.29 1.27zM29.38 90.03l3.49-.54-10.19-66.28-3.5.54Zm4.8-.74 3.5-.54-10.94-71.16-3.5.54Zm8.22-1.27 3.49-.54-11.6-75.44-3.5.54Zm4.8-.74 3.5-.54-10.58-68.78-3.5.54Zm8.11-1.24 3.5-.54-9.4-61.1-3.5.53zm4.81-.74 3.5-.54-9.76-63.44-3.5.53z',
    viewBox: '0 0 128 128',
    color: '#F46800',
  },
  keda: { src: '/media/brands/keda.webp' },
  sops: { src: '/media/brands/sops.webp' },
  restic: { src: '/media/brands/restic.webp' },
  devfolio: { src: '/media/brands/devfolio.webp' },
  iitm: { src: '/media/brands/iitm.webp' },
};

export const brands: Record<string, Brand> = {
  ...Object.fromEntries(
    Object.entries(simple).map(([key, icon]) => [
      key,
      { path: icon.path, color: readable(icon.hex) },
    ])
  ),
  ...custom,
};
