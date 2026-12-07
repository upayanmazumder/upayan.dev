import { Section } from '@/components/shell/section';
import { profile } from '@/data/profile';

// Figures like "134K+" or "30K+" carry the point of each line, so they render in full foreground weight.
const FIGURE = /(\d[\d.,]*[KMB]?\+)/;

export function About() {
  return (
    <Section id="about" title="About">
      <ul className="flex flex-col gap-2.5 text-[0.9375rem] leading-relaxed text-muted-foreground lg:text-base">
        {profile.about.map(line => (
          <li
            key={line}
            className="relative pl-4 before:absolute before:top-[0.7em] before:left-0 before:h-px before:w-2 before:bg-line-strong"
          >
            {line.split(FIGURE).map((part, i) =>
              i % 2 === 1 ? (
                <strong key={i} className="font-medium text-foreground">
                  {part}
                </strong>
              ) : (
                part
              )
            )}
          </li>
        ))}
      </ul>
    </Section>
  );
}
