import type { RepoEntry } from './contents';
import { hrefFor } from './paths';

/** Submodules point at other repositories, so they open on GitHub instead of inside the browser. */
export function entryLinkAttributes(entry: RepoEntry) {
  if (entry.type === 'submodule' && entry.html_url) {
    return { href: entry.html_url, target: '_blank', rel: 'noreferrer' } as const;
  }
  return { href: hrefFor(entry.path), 'data-astro-prefetch': '', 'data-pending-link': '' } as const;
}
