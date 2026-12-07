import type { Sponsor } from './types';

export interface NavItem {
  label: string;
  href: string;
}

/** Footer sitemap links. */
export const navItems: NavItem[] = [
  { label: 'Home', href: '/' },
  { label: 'Experience', href: '/#work' },
  { label: 'Projects', href: '/#projects' },
  { label: 'Certificates', href: '/certificates' },
  { label: 'DevJourney', href: '/devjourney' },
  { label: 'Resume', href: '/Upayan_Mazumder_Resume.pdf' },
];

export const contact = {
  title: 'Let’s build something',
  /** Chosen by `profile.openToWork`. */
  lead: {
    open: 'Open to full-time roles and internships. Email is the fastest way to reach me.',
    closed:
      'Not looking for new roles right now, but happy to talk. Email is the fastest way to reach me.',
  },
};

export const sponsors: Sponsor[] = [{ name: 'Max', handle: '@Hax', logo: '/sponsors/hax.png' }];
