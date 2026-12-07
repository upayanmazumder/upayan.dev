import { ExpandableList } from '@/components/projects/expandable-list';
import { ProjectRow } from '@/components/projects/project-row';
import { Section } from '@/components/shell/section';
import { projects } from '@/data/projects';

export function MoreProjects() {
  return (
    <Section
      id="more"
      title="More builds"
      lead="Smaller products, event platforms, and internal tools."
    >
      <ExpandableList
        initial={6}
        items={projects.map(project => ({
          id: project.slug,
          node: <ProjectRow project={project} />,
        }))}
      />
    </Section>
  );
}
