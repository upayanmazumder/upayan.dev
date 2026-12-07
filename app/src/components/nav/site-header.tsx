import Link from 'next/link';

import { buttonVariants } from '@/components/ui/button';
import { profile } from '@/data/profile';

import { PaletteButton } from './palette-button';

export function SiteHeader() {
  return (
    <header className="sticky top-0 z-50 border-b border-line bg-background/80 backdrop-blur-md">
      <div className="column flex h-14 items-center justify-between">
        <Link href="/" className="font-ui text-sm font-semibold">
          {profile.name}
        </Link>
        <div className="flex items-center gap-2">
          <PaletteButton />
          <a
            href={profile.resume}
            target="_blank"
            rel="noreferrer"
            className={buttonVariants({ size: 'sm' })}
          >
            Resume
          </a>
        </div>
      </div>
    </header>
  );
}
