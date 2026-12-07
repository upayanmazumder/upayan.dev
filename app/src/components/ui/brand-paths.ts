import {
  siArgo,
  siCloudflare,
  siDiscord,
  siDocker,
  siExpress,
  siFacebook,
  siFastapi,
  siFirebase,
  siGithub,
  siGo,
  siGrafana,
  siGravatar,
  siGsap,
  siInstagram,
  siKaggle,
  siKubernetes,
  siLeetcode,
  siMinio,
  siMongodb,
  siNextdotjs,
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
} from 'simple-icons';

// Named imports only: `import * as` from simple-icons ships every icon (about 2 MB) to the browser.
const simple = {
  siArgo,
  siCloudflare,
  siDiscord,
  siDocker,
  siExpress,
  siFacebook,
  siFastapi,
  siFirebase,
  siGithub,
  siGo,
  siGrafana,
  siGravatar,
  siGsap,
  siInstagram,
  siKaggle,
  siKubernetes,
  siLeetcode,
  siMinio,
  siMongodb,
  siNextdotjs,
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

export interface Brand {
  path: string;
  /** Hover colour: the brand hex, or the foreground when the hex is too dark to read on the page. */
  color: string;
}

/** Brand hex, or the foreground when its WCAG relative luminance is under 0.11 (< 3:1 on #0a0a0a). */
function readable(hex: string): string {
  const [r, g, b] = [0, 2, 4].map(i => {
    const c = parseInt(hex.slice(i, i + 2), 16) / 255;
    return c <= 0.04045 ? c / 12.92 : ((c + 0.055) / 1.055) ** 2.4;
  }) as [number, number, number];
  const luminance = 0.2126 * r + 0.7152 * g + 0.0722 * b;
  return luminance < 0.11 ? 'var(--foreground)' : `#${hex}`;
}

/** Brands that simple-icons no longer ships. 24×24 viewBox. */
const custom: Record<string, Brand> = {
  linkedin: {
    path: 'M20.45 20.45h-3.56v-5.57c0-1.33-.02-3.04-1.85-3.04-1.86 0-2.14 1.45-2.14 2.94v5.67H9.35V9h3.41v1.56h.05c.48-.9 1.64-1.85 3.37-1.85 3.6 0 4.27 2.37 4.27 5.46v6.28zM5.34 7.43a2.06 2.06 0 1 1 0-4.13 2.06 2.06 0 0 1 0 4.13zM7.12 20.45H3.56V9h3.56v11.45zM22.22 0H1.77C.79 0 0 .77 0 1.73v20.54C0 23.23.79 24 1.77 24h20.45c.98 0 1.78-.77 1.78-1.73V1.73C24 .77 23.2 0 22.22 0z',
    color: '#0A66C2',
  },
  microsoft: {
    path: 'M0 0h11.4v11.4H0zM12.6 0H24v11.4H12.6zM0 12.6h11.4V24H0zM12.6 12.6H24V24H12.6z',
    color: '#00A4EF',
  },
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
