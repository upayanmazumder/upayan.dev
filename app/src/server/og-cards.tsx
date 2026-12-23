import { certificates } from '@/data/certificates';
import { profile } from '@/data/profile';
import type { FeaturedProject } from '@/data/types';
import { OG_COLORS, OgFrame } from '@/lib/og';

export function HomeCard() {
  return <OgFrame eyebrow={profile.role} title={profile.name} description={profile.sentence} />;
}

export function CertificatesCard() {
  const issuers = new Set(certificates.map(cert => cert.group)).size;
  return (
    <OgFrame
      eyebrow="Certificates"
      title="Courses, hackathons, and events"
      description={`${certificates.length} certificates from ${issuers} issuers.`}
    />
  );
}

export function DevJourneyCard() {
  return (
    <OgFrame
      eyebrow="DevJourney"
      title="Code I wrote while learning"
      description="Every piece of it, browsable folder by folder."
    />
  );
}

export function ProjectCard({ project }: { project: FeaturedProject }) {
  return (
    <OgFrame
      eyebrow={`${project.org ? `${project.org} · ` : ''}Selected work`}
      title={project.name}
      description={project.summary}
    >
      {project.metrics.length > 0 ? (
        <div style={{ display: 'flex', gap: 16, marginTop: 8 }}>
          {project.metrics.map(metric => (
            <div
              key={metric.label}
              style={{
                display: 'flex',
                alignItems: 'baseline',
                gap: 12,
                padding: '12px 20px',
                borderRadius: 999,
                border: `1px solid ${OG_COLORS.line}`,
                background: OG_COLORS.surface,
              }}
            >
              <span
                style={{
                  display: 'flex',
                  fontFamily: 'Mono',
                  fontSize: 30,
                  color: OG_COLORS.foreground,
                }}
              >
                {metric.value}
                <span style={{ color: OG_COLORS.tint }}>{metric.suffix ?? ''}</span>
              </span>
              <span style={{ fontSize: 22, color: OG_COLORS.muted }}>{metric.label}</span>
            </div>
          ))}
        </div>
      ) : null}
    </OgFrame>
  );
}
