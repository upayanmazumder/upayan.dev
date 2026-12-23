import { bundledLanguages, codeToHtml, type ShikiTransformer } from 'shiki';

import { cn } from '@/lib/utils';

const paneBackground: ShikiTransformer = {
  name: 'devjourney:pane-background',
  pre(node) {
    // The surrounding pane supplies `bg-surface` and padding.
    delete node.properties.style;
    delete node.properties.tabindex;
  },
};

const lineNumbers: ShikiTransformer = {
  name: 'devjourney:line-numbers',
  line(node, line) {
    node.children.unshift({
      type: 'element',
      tagName: 'span',
      properties: { class: 'ln', 'aria-hidden': 'true' },
      children: [{ type: 'text', value: String(line) }],
    });
  },
};

/** Server-side highlighted HTML; unknown language ids render as plain text. */
export async function highlight(
  code: string,
  language: string,
  withLineNumbers = true
): Promise<string> {
  return codeToHtml(code, {
    lang: language in bundledLanguages ? language : 'text',
    theme: 'github-dark-dimmed',
    transformers: withLineNumbers ? [paneBackground, lineNumbers] : [paneBackground],
  });
}

/** Classes for the element that holds Shiki's `pre`. */
export function codeBlockClass(withLineNumbers: boolean, className?: string): string {
  return cn(
    'font-mono text-[0.8125rem] leading-6',
    '[&_pre]:overflow-x-auto [&_pre]:py-4 [&_pre]:font-mono',
    withLineNumbers ? '[&_pre]:pr-6' : '[&_pre]:px-5',
    '[&_.ln]:mr-5 [&_.ln]:inline-block [&_.ln]:w-12 [&_.ln]:pr-1 [&_.ln]:text-right [&_.ln]:text-muted-foreground/45 [&_.ln]:select-none',
    className
  );
}
