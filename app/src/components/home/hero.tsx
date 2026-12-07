import Image from 'next/image';
import { ArrowUpRight } from 'lucide-react';

import { BrandIcon } from '@/components/ui/brand-icon';
import { buttonVariants } from '@/components/ui/button';
import { primarySocials, profile } from '@/data/profile';

import { HeroMeta } from './_top/hero/hero-meta';
import { PresenceLine } from './_top/live/presence-line';

/** Brand intro on the blobs: photo, name, pitch, contact, and primary socials. */
export function Hero() {
  const [first = '', ...rest] = profile.name.split(' ');
  const last = rest.join(' ');

  return (
    <section aria-label="Intro" className="column pt-14 pb-10 md:pt-24 md:pb-14">
      <div className="flex flex-wrap items-center gap-x-4 gap-y-3">
        <Image
          src={profile.photo}
          alt={`Portrait of ${profile.name}`}
          width={112}
          height={112}
          preload
          className="size-14 rounded-full border border-line-strong bg-surface object-cover"
        />
        <span className="font-ui text-sm text-muted-foreground">{profile.role}</span>
        <span className="inline-flex items-center gap-2 rounded-full border border-line-strong px-2.5 py-1 font-ui text-xs text-muted-foreground">
          <span aria-hidden className="size-1.5 rounded-full bg-tint" />
          {profile.status}
        </span>
      </div>

      <h1 className="mt-7 font-display text-[clamp(3rem,10vw,5.5rem)] leading-[0.95] font-semibold tracking-[-0.03em]">
        <span className="block">{first}</span>
        <span className="block text-muted-foreground">{last}</span>
      </h1>

      <p className="mt-6 max-w-2xl text-xl leading-snug text-foreground/90 md:text-2xl">
        {profile.sentence}
      </p>
      <p className="mt-3 text-muted-foreground">{profile.currently.join(' · ')}</p>

      <HeroMeta className="mt-5" />

      <div className="mt-7 flex flex-wrap gap-2">
        <a
          href={profile.resume}
          target="_blank"
          rel="noreferrer"
          className={buttonVariants({ size: 'lg' })}
        >
          Resume
          <ArrowUpRight aria-hidden />
        </a>
        {primarySocials.map(social => (
          <a
            key={social.id}
            href={social.href}
            target="_blank"
            rel="noreferrer"
            aria-label={`${social.label} ${social.handle ?? ''}`.trim()}
            className={buttonVariants({ variant: 'outline', size: 'lg' })}
          >
            <BrandIcon
              icon={social.icon}
              name={social.label}
              className="size-4 text-muted-foreground"
            />
            {social.label}
          </a>
        ))}
      </div>

      <PresenceLine className="mt-6" />
    </section>
  );
}
