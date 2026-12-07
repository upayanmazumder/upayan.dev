import type { Metric, Social } from './types';

export const profile = {
  name: 'Upayan Mazumder',
  firstName: 'Upayan',
  role: 'Full-stack & platform engineer',
  sentence: 'I build web products and the infrastructure that runs them.',
  currently: [
    'Junior Software Engineer at 797th LLC',
    'Full Stack Developer Intern at ACEVO Global',
    'Infrastructure lead for VCAP at VIT',
  ],
  /** Shows the availability badge in the hero and switches the contact line to the hiring copy. */
  openToWork: false,
  status: 'Open to full-time & internships',
  location: 'India',
  timeZone: 'Asia/Kolkata',
  email: 'mail@upayan.dev',
  phone: '+91 85097 01939',
  phoneHref: 'tel:+918509701939',
  resume: '/Upayan_Mazumder_Resume.pdf',
  photo: '/upayan.webp',
  site: 'https://upayan.dev',
  repo: 'https://github.com/upayanmazumder/upayan.dev',
  githubUser: 'upayanmazumder',
  githubSponsors: 'https://github.com/sponsors/upayanmazumder',
  about: [
    'Studying Computer Science (Data Science) at VIT Vellore and Data Science at IIT Madras.',
    'I own products end to end: the interface, the services behind it, and the servers they run on.',
    'Lead infrastructure for VCAP at VIT; kept Papers fast for 134K+ students through exam-season spikes.',
  ],
} as const;

/** Headline numbers shown in the metrics strip under the hero. */
export const heroMetrics: Metric[] = [
  { value: 134, suffix: 'K+', label: 'students served by Papers' },
  { value: 3.3, suffix: 'M+', label: 'Papers page views' },
  { value: 30, suffix: 'K+', label: 'students use FFCS-inator' },
];

/** Shown as prominent buttons in the hero. */
export const primarySocials: Social[] = [
  {
    id: 'github',
    label: 'GitHub',
    handle: '@upayanmazumder',
    href: 'https://github.com/upayanmazumder',
    icon: 'siGithub',
  },
  {
    id: 'linkedin',
    label: 'LinkedIn',
    handle: 'in/upayanmazumder',
    href: 'https://www.linkedin.com/in/upayanmazumder/',
    icon: 'linkedin',
  },
];

/** Shown in the contact block after the primary socials. */
export const otherSocials: Social[] = [
  {
    id: 'leetcode',
    label: 'LeetCode',
    href: 'https://leetcode.com/u/upayanmazumder/',
    icon: 'siLeetcode',
  },
  {
    id: 'kaggle',
    label: 'Kaggle',
    href: 'https://www.kaggle.com/upayanmazumder',
    icon: 'siKaggle',
  },
  { id: 'devfolio', label: 'Devfolio', href: 'https://devfolio.co/@Upayan', icon: 'devfolio' },
  {
    id: 'mslearn',
    label: 'Microsoft Learn',
    href: 'https://learn.microsoft.com/en-gb/users/upayan',
    icon: 'microsoft',
  },
  {
    id: 'iitm',
    label: 'IIT Madras',
    href: 'https://ds.study.iitm.ac.in/student/24F2002974',
    icon: 'iitm',
  },
  {
    id: 'discord',
    label: 'Discord',
    href: 'https://discord.com/users/1240025366853193758',
    icon: 'siDiscord',
  },
  {
    id: 'instagram',
    label: 'Instagram',
    href: 'https://www.instagram.com/upayan.mazumder/',
    icon: 'siInstagram',
  },
  {
    id: 'facebook',
    label: 'Facebook',
    href: 'https://www.facebook.com/upayan.mazumder',
    icon: 'siFacebook',
  },
  {
    id: 'gravatar',
    label: 'Gravatar',
    href: 'https://gravatar.com/upayanmazumder',
    icon: 'siGravatar',
  },
];
