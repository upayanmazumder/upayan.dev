import { describe, expect, it } from 'vitest';

import { breadcrumbNode, canonicalUrl, personNode, serializeJsonLd } from '../seo';

describe('seo', () => {
  it('builds canonical URLs on the site origin without trailing slashes', () => {
    expect(canonicalUrl('/')).toBe('https://upayan.dev/');
    expect(canonicalUrl('/certificates/')).toBe('https://upayan.dev/certificates');
    expect(canonicalUrl('/devjourney/C%20Programs')).toBe(
      'https://upayan.dev/devjourney/C%20Programs'
    );
  });

  it('escapes `<` so JSON-LD can never close its script tag', () => {
    const json = serializeJsonLd([{ '@type': 'Thing', name: '</script><b>' }]);
    expect(json).not.toContain('<');
    expect(JSON.parse(json)).toEqual({
      '@context': 'https://schema.org',
      '@graph': [{ '@type': 'Thing', name: '</script><b>' }],
    });
  });

  it('describes the person with profile links and an id other nodes reference', () => {
    const person = personNode();
    expect(person['@id']).toBe('https://upayan.dev/#person');
    expect(person.sameAs).toContain('https://github.com/upayanmazumder');
  });

  it('numbers breadcrumb items from one', () => {
    const crumbs = breadcrumbNode('/certificates', [
      { name: 'Home', path: '/' },
      { name: 'Certificates', path: '/certificates' },
    ]);
    expect(crumbs.itemListElement).toEqual([
      { '@type': 'ListItem', position: 1, name: 'Home', item: 'https://upayan.dev/' },
      {
        '@type': 'ListItem',
        position: 2,
        name: 'Certificates',
        item: 'https://upayan.dev/certificates',
      },
    ]);
  });
});
