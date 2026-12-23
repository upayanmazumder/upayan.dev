import type { Element, ElementContent, Root } from 'hast';
import { toString } from 'hast-util-to-string';
import rehypeStringify from 'rehype-stringify';
import remarkGfm from 'remark-gfm';
import remarkParse from 'remark-parse';
import remarkRehype from 'remark-rehype';
import { unified } from 'unified';
import { visit } from 'unist-util-visit';

import { codeBlockClass, highlight } from './highlight';
import { hrefFor, parentOf, pathFromSegments } from './paths';

const SCHEME = /^[a-z][a-z\d+.-]*:/i;
/** The protocols react-markdown allowed; anything else (`javascript:`, `data:`) is dropped. */
const SAFE_PROTOCOL = /^(?:https?|ircs?|mailto|xmpp):/i;

/** `url`, or an empty string when it uses a protocol that could run script. */
export function safeUrl(url: string): string {
  return SCHEME.test(url) && !SAFE_PROTOCOL.test(url) ? '' : url;
}

/** Relative repo links stay inside DevJourney; anchors and absolute URLs pass through. */
export function resolveLink(href: string, path: string): { href: string; external: boolean } {
  if (href.startsWith('#')) return { href, external: false };
  if (SCHEME.test(href) || href.startsWith('//')) return { href, external: true };
  const base = `https://repo.invalid/${parentOf(path) ? `${parentOf(path)}/` : ''}`;
  const url = new URL(href, base);
  const repoPath = pathFromSegments(url.pathname.split('/').filter(Boolean));
  return { href: `${hrefFor(repoPath)}${url.hash}`, external: false };
}

/**
 * Heading levels move down one, because the page already has its own `h1` (the file or folder
 * name). Each keeps the style of the level the author wrote.
 */
const HEADINGS: Record<string, { tag: string; class: string }> = {
  h1: { tag: 'h2', class: 'mt-2 mb-6 text-3xl font-semibold md:text-4xl' },
  h2: {
    tag: 'h3',
    class: 'mt-12 mb-4 border-b border-line pb-2 text-2xl font-semibold first:mt-0',
  },
  h3: { tag: 'h4', class: 'mt-8 mb-3 text-xl font-semibold' },
  h4: { tag: 'h5', class: 'mt-6 mb-2 text-lg font-semibold' },
  h5: { tag: 'h6', class: 'mt-6 mb-2 font-semibold' },
  h6: { tag: 'h6', class: 'mt-6 mb-2 label' },
};

const CLASSES: Record<string, string> = {
  p: 'my-4 leading-7 text-foreground/85',
  ul: 'my-4 list-disc space-y-1.5 pl-6 marker:text-tint/70',
  ol: 'my-4 list-decimal space-y-1.5 pl-6 marker:font-mono marker:text-muted-foreground',
  li: 'leading-7 text-foreground/85',
  blockquote: 'my-6 border-l-2 border-tint/60 pl-4 text-muted-foreground',
  hr: 'my-10 border-line',
  table: 'w-full border-collapse text-sm',
  th: 'border-b border-line bg-surface-2 px-3 py-2 text-left font-ui font-semibold',
  td: 'border-b border-line px-3 py-2 align-top',
  code: 'rounded-md border border-line bg-surface-2 px-1.5 py-0.5 font-mono text-[0.85em] text-foreground',
};

const LINK_CLASS =
  'text-tint underline decoration-tint/40 underline-offset-4 transition-colors hover:decoration-tint';

/** hast keeps classes as a list. */
const classes = (value: string) => value.split(' ');

const element = (tagName: string, className: string, children: ElementContent[]): Element => ({
  type: 'element',
  tagName,
  properties: { className: classes(className) },
  children,
});

/** Code fences highlighted with Shiki; everything else styled the way the site writes prose. */
function rehypeDevJourney(path: string, downloadUrl: string | null) {
  return async (tree: Root) => {
    const blocks: { node: Element; parent: Element | Root; index: number }[] = [];
    visit(tree, 'element', (node, index, parent) => {
      if (!parent || index === undefined) return;
      const { tagName } = node;
      if (tagName === 'pre') {
        blocks.push({ node, parent, index });
        return 'skip';
      }
      if (HEADINGS[tagName]) {
        node.properties.className = classes(HEADINGS[tagName].class);
        node.tagName = HEADINGS[tagName].tag;
      } else if (CLASSES[tagName]) {
        node.properties.className = classes(CLASSES[tagName]);
      }
      if (tagName === 'table') {
        parent.children[index] = element(
          'div',
          'my-6 overflow-x-auto rounded-lg border border-line',
          [node]
        );
      } else if (tagName === 'a') {
        const href = safeUrl(String(node.properties.href ?? ''));
        const link = href ? resolveLink(href, path) : { href: '', external: false };
        node.properties = { href: link.href, className: classes(LINK_CLASS) };
        if (link.external) Object.assign(node.properties, { target: '_blank', rel: 'noreferrer' });
      } else if (tagName === 'img') {
        const src = typeof node.properties.src === 'string' ? safeUrl(node.properties.src) : '';
        if (!src) {
          parent.children.splice(index, 1);
          return index;
        }
        const resolved =
          SCHEME.test(src) || !downloadUrl ? src : new URL(src, downloadUrl).toString();
        node.properties = {
          src: resolved,
          alt: String(node.properties.alt ?? ''),
          loading: 'lazy',
          className: classes('my-4 inline-block max-w-full rounded-lg'),
        };
      }
    });

    await Promise.all(
      blocks.map(async ({ node, parent, index }) => {
        const code = node.children.find(
          (child): child is Element => child.type === 'element' && child.tagName === 'code'
        );
        const classes = code?.properties.className;
        const language =
          (Array.isArray(classes) ? classes : [])
            .map(String)
            .find(name => name.startsWith('language-'))
            ?.slice('language-'.length) ?? 'text';
        const html = await highlight(toString(code ?? node).replace(/\n$/, ''), language, false);
        parent.children[index] = element(
          'div',
          'my-6 overflow-hidden rounded-xl border border-line bg-background/60',
          [element('div', codeBlockClass(false), [{ type: 'raw', value: html } as never])]
        );
      })
    );
  };
}

/**
 * GitHub-flavoured Markdown rendered on the server. Raw HTML in the file is dropped, so repo files
 * cannot inject markup; only Shiki's own escaped output is inserted.
 */
export async function renderMarkdown(
  source: string,
  path: string,
  downloadUrl: string | null
): Promise<string> {
  const file = await unified()
    .use(remarkParse)
    .use(remarkGfm)
    .use(remarkRehype)
    .use(() => rehypeDevJourney(path, downloadUrl))
    .use(rehypeStringify, { allowDangerousHtml: true })
    .process(source);
  return String(file);
}
