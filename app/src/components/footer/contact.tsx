import { BrandIcon } from '@/components/ui/brand-icon';
import { buttonVariants } from '@/components/ui/button';
import { otherSocials, primarySocials, profile } from '@/data/profile';
import { contact } from '@/data/site';

import { CopyEmailButton } from './copy-email-button';

export function Contact() {
  return (
    <section id="contact" aria-labelledby="contact-title" className="border-t border-line">
      <div className="column py-14 md:border-x md:border-line md:py-20">
        <h2 id="contact-title" className="text-2xl font-semibold md:text-3xl">
          {contact.title}
        </h2>
        <p className="mt-2 max-w-prose text-muted-foreground">
          {profile.openToWork ? contact.lead.open : contact.lead.closed}
        </p>
        <div className="mt-6 flex flex-wrap items-center gap-3">
          <CopyEmailButton />
          <a
            href={profile.resume}
            target="_blank"
            rel="noreferrer"
            className={buttonVariants({ size: 'lg' })}
          >
            Resume
          </a>
          <a
            href={profile.phoneHref}
            className="font-mono text-xs text-muted-foreground transition-colors hover:text-foreground focus-visible:text-foreground"
          >
            {profile.phone}
          </a>
        </div>
        <ul className="mt-8 flex flex-wrap gap-2">
          {[...primarySocials, ...otherSocials].map(social => (
            <li key={social.href}>
              <a
                href={social.href}
                target="_blank"
                rel="noreferrer"
                aria-label={social.label}
                title={social.label}
                className="flex size-9 items-center justify-center rounded-md border border-line text-muted-foreground transition-colors hover:border-line-strong"
              >
                <BrandIcon icon={social.icon} name={social.label} className="size-4" />
              </a>
            </li>
          ))}
        </ul>
      </div>
    </section>
  );
}
