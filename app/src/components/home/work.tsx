import { OrgEntry } from '@/components/experience/org-entry';
import { Section } from '@/components/shell/section';
import { work } from '@/data/experience';

export function Work() {
  return (
    <Section id="work" title="Experience" lead="Jobs and internships.">
      <ol className="flex flex-col gap-10">
        {work.map(org => (
          <OrgEntry key={org.id} org={org} />
        ))}
      </ol>
    </Section>
  );
}
