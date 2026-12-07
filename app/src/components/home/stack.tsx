import { Section } from '@/components/shell/section';
import { BrandIcon } from '@/components/ui/brand-icon';
import { stack } from '@/data/stack';

export function Stack() {
  return (
    <Section
      id="stack"
      title="Stack"
      lead="Languages, frameworks, and infrastructure I use in production."
    >
      <div className="grid gap-x-6 gap-y-4 sm:grid-cols-[10rem_1fr]">
        {stack.map(group => (
          <div key={group.label} className="contents">
            <h3 className="pt-1.5 label">{group.label}</h3>
            <ul className="flex flex-wrap gap-1.5">
              {group.items.map(item => (
                <li
                  key={item.name}
                  data-hover-scope
                  className="inline-flex items-center gap-1.5 rounded-md border border-line px-2 py-1 text-[0.8125rem] text-muted-foreground transition-colors hover:border-line-strong hover:text-foreground"
                >
                  <BrandIcon icon={item.icon} name={item.name} className="size-3.5" />
                  {item.name}
                </li>
              ))}
            </ul>
          </div>
        ))}
      </div>
    </Section>
  );
}
