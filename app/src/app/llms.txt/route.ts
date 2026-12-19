import { work } from '@/data/experience';
import { profile } from '@/data/profile';
import { featuredProjects } from '@/data/projects';
import { env } from '@/env';

export const dynamic = 'force-static';

export function GET(): Response {
  const base = env.NEXT_PUBLIC_SITE_URL;
  const lines = [
    `# ${profile.name}`,
    '',
    `> ${profile.role}. ${profile.sentence}`,
    '',
    ...profile.about,
    '',
    '## Pages',
    '',
    `- [Home](${base}): About, experience, projects, stack, and contact.`,
    `- [Certificates](${base}/certificates): Certifications and credentials.`,
    `- [DevJourney](${base}/devjourney): Code written while learning, browsable by folder.`,
    `- [Resume](${base}${profile.resume}): PDF resume.`,
    '',
    '## Projects',
    '',
    ...featuredProjects.map(
      project => `- [${project.name}](${base}/projects/${project.slug}): ${project.summary}`
    ),
    '',
    '## Experience',
    '',
    ...work.flatMap(org =>
      org.roles.map(
        role => `- ${role.title}, ${org.name} (${role.start} to ${role.end ?? 'present'})`
      )
    ),
    '',
    '## Contact',
    '',
    `- Email: ${profile.email}`,
    `- GitHub: https://github.com/${profile.githubUser}`,
    `- Source: ${profile.repo}`,
    '',
  ];
  return new Response(lines.join('\n'), {
    headers: { 'Content-Type': 'text/plain; charset=utf-8' },
  });
}
