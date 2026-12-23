import { describe, expect, it } from 'vitest';

import { renderMarkdown, resolveLink, safeUrl } from '../markdown';

describe('renderMarkdown', () => {
  it('moves headings down one level and keeps the style of the written level', async () => {
    const html = await renderMarkdown('# Title\n\n## Part', 'README.md', null);
    expect(html).toContain('<h2 class="mt-2 mb-6 text-3xl font-semibold md:text-4xl">Title</h2>');
    expect(html).toMatch(/<h3 class="mt-12 [^"]*">Part<\/h3>/);
  });

  it('drops raw HTML and links that could run script', async () => {
    const html = await renderMarkdown(
      '<script>alert(1)</script>\n\n[x](javascript:alert(1)) <img src=x onerror=alert(1)>',
      'README.md',
      null
    );
    expect(html).not.toContain('<script');
    expect(html).not.toContain('onerror');
    expect(html).not.toContain('javascript:');
  });

  it('keeps repository links inside DevJourney and opens other sites in a new tab', async () => {
    const html = await renderMarkdown(
      '[sibling](../C%20Programs/a.c) [site](https://example.com)',
      'Python/notes.md',
      null
    );
    expect(html).toContain('href="/devjourney/C%20Programs/a.c"');
    expect(html).toContain('href="https://example.com"');
    expect(html).toContain('target="_blank"');
  });

  it('resolves relative images against the raw file URL', async () => {
    const html = await renderMarkdown(
      '![logo](img/logo.png)',
      'Python/notes.md',
      'https://raw.githubusercontent.com/u/r/main/Python/notes.md'
    );
    expect(html).toContain('src="https://raw.githubusercontent.com/u/r/main/Python/img/logo.png"');
    expect(html).toContain('loading="lazy"');
  });

  it('highlights fenced code with Shiki', async () => {
    const html = await renderMarkdown('```js\nconst a = 1;\n```', 'README.md', null);
    expect(html).toContain('class="shiki github-dark-dimmed"');
    expect(html).not.toContain('class="ln"');
  });

  it('wraps tables so wide ones scroll', async () => {
    const html = await renderMarkdown('| a |\n|---|\n| 1 |', 'README.md', null);
    expect(html).toMatch(/<div class="my-6 overflow-x-auto[^"]*"><table/);
  });
});

describe('links', () => {
  it('passes anchors through and blocks unsafe protocols', () => {
    expect(resolveLink('#usage', 'README.md')).toEqual({ href: '#usage', external: false });
    expect(safeUrl('javascript:alert(1)')).toBe('');
    expect(safeUrl('mailto:a@b.c')).toBe('mailto:a@b.c');
    expect(safeUrl('docs/a.md')).toBe('docs/a.md');
  });
});
