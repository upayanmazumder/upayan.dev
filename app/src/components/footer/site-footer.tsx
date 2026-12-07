import Link from 'next/link';

import { profile } from '@/data/profile';
import { navItems } from '@/data/site';

import { Contact } from './contact';
import { fetchLatestTag } from './fetch-latest-tag';
import { FooterClock } from './footer-clock';
import { Wordmark } from './wordmark';

const sha = process.env.VERCEL_GIT_COMMIT_SHA;
const linkClass = 'transition-colors hover:text-foreground focus-visible:text-foreground';

export async function SiteFooter() {
  const latestTag = await fetchLatestTag();
  return (
    <>
      <Contact />
      <footer className="border-t border-line">
        <div className="column flex flex-col gap-8 pb-8 md:border-x md:border-line">
          <Wordmark />
          <div className="flex flex-wrap items-center justify-between gap-x-6 gap-y-3 font-mono text-xs text-muted-foreground">
            <span>© 2026 {profile.name}</span>
            <nav aria-label="Sitemap">
              <ul className="flex flex-wrap gap-x-4 gap-y-1">
                {navItems.map(item => (
                  <li key={item.href}>
                    <Link href={item.href} className={linkClass}>
                      {item.label}
                    </Link>
                  </li>
                ))}
                <li>
                  <a href={profile.repo} target="_blank" rel="noreferrer" className={linkClass}>
                    Source ↗
                  </a>
                </li>
              </ul>
            </nav>
            {latestTag ? (
              <a
                href={`${profile.repo}/releases/tag/${encodeURIComponent(latestTag)}`}
                target="_blank"
                rel="noreferrer"
                className={linkClass}
              >
                {latestTag}
              </a>
            ) : (
              <span>Latest release unavailable</span>
            )}
            {sha ? (
              <a
                href={`${profile.repo}/commit/${sha}`}
                target="_blank"
                rel="noreferrer"
                className={linkClass}
              >
                {sha.slice(0, 7)}
              </a>
            ) : null}
            <FooterClock />
          </div>
        </div>
      </footer>
    </>
  );
}
