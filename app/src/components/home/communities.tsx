import { OrgRow } from '@/components/experience/org-row';
import { Section } from '@/components/shell/section';
import { communities } from '@/data/experience';

export function Communities() {
  return (
    <Section id="communities" title="Communities" lead="Technical chapters I help run at college.">
      <ul>
        {communities.map(org => (
          <OrgRow key={org.id} org={org} />
        ))}
      </ul>
    </Section>
  );
}
