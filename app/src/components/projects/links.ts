import { siGithub, siPypi } from 'simple-icons';

/** Absolute http(s) URLs open in a new tab; site paths stay in it. */
export const isExternal = (href: string) => /^https?:\/\//.test(href);

/** Attributes for a link that may leave the site. */
export function linkAttributes(href: string) {
  return isExternal(href)
    ? ({ href, target: '_blank', rel: 'noreferrer' } as const)
    : ({ href, 'data-astro-prefetch': '' } as const);
}

const BRANDS = { 'github.com': siGithub, 'pypi.org': siPypi } as const;

/** Hostname without `www.`; `null` for relative or malformed URLs. */
function hostOf(href: string): string | null {
  try {
    return new URL(href).hostname.replace(/^www\./, '');
  } catch {
    return null;
  }
}

/** SVG path of the brand for known hosts; `null` means the globe glyph. */
export function linkBrandPath(href: string): string | null {
  const host = hostOf(href);
  return host && host in BRANDS ? BRANDS[host as keyof typeof BRANDS].path : null;
}
