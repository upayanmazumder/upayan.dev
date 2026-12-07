'use client';

import { useId, useRef, useState, type ReactNode } from 'react';
import { ChevronDown } from 'lucide-react';

import { cn } from '@/lib/utils';

interface ExpandableListProps {
  /** Server-rendered rows, keyed by id. */
  items: { id: string; node: ReactNode }[];
  initial: number;
}

/** Ruled list that shows `initial` rows until expanded. Without JS every row stays visible. */
export function ExpandableList({ items, initial }: ExpandableListProps) {
  const [expanded, setExpanded] = useState(false);
  const listId = useId();
  const list = useRef<HTMLUListElement>(null);

  const toggle = () => {
    if (expanded && list.current && list.current.getBoundingClientRect().top < 0) {
      list.current.scrollIntoView({ block: 'start' });
    }
    setExpanded(!expanded);
  };

  return (
    <div className="flex flex-col gap-4">
      <ul ref={list} id={listId}>
        {items.map((item, index) => (
          <li
            key={item.id}
            className={cn(
              'border-b border-line last:border-b-0',
              !expanded && index >= initial && '[html.js_&]:hidden'
            )}
          >
            {item.node}
          </li>
        ))}
      </ul>
      {items.length > initial ? (
        <button
          type="button"
          onClick={toggle}
          aria-expanded={expanded}
          aria-controls={listId}
          className="inline-flex w-fit items-center gap-2 rounded-md border border-line px-3 py-1.5 font-ui text-xs font-medium text-muted-foreground transition-colors hover:border-line-strong hover:text-foreground [html:not(.js)_&]:hidden"
        >
          {expanded ? 'Show less' : `Show all ${items.length}`}
          <ChevronDown
            aria-hidden
            className={cn(
              'size-3.5 transition-transform motion-reduce:transition-none',
              expanded && 'rotate-180'
            )}
          />
        </button>
      ) : null}
    </div>
  );
}
