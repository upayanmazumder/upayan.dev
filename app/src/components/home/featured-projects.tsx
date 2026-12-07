import { FeaturedRow } from '@/components/projects/featured-row';
import { Section } from '@/components/shell/section';
import { featuredProjects } from '@/data/projects';

export function FeaturedProjects() {
  return (
    <Section id="projects" title="Selected work" lead="Three projects I am most proud of.">
      <ol>
        {featuredProjects.map(project => (
          <FeaturedRow key={project.slug} project={project} />
        ))}
      </ol>
    </Section>
  );
}
