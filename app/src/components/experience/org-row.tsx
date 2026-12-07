import { Logo } from '@/components/ui/brand-icon';
import type { Organization } from '@/data/types';
import { formatPeriod } from '@/utils';

import { orgSpan } from './org-span';
import { RoleDetails } from './role-details';

/** Collapsed community row; opening it shows the org details and every role. */
export function OrgRow({ org }: { org: Organization }) {
  const span = orgSpan(org.roles);
  return (
    <li className="border-b border-line last:border-b-0">
      <details className="group/org">
        <summary
          data-hover-scope
          className="flex cursor-pointer list-none items-center gap-3 py-4 [&::-webkit-details-marker]:hidden"
        >
          <Logo name={org.name} src={org.logo} size={32} className="size-8" />
          <span className="flex min-w-0 flex-1 flex-col gap-0.5">
            <span className="font-ui text-sm font-semibold text-foreground">{org.name}</span>
            <span className="font-mono text-xs text-muted-foreground">
              {org.roles[0]?.title} · {formatPeriod(span.start, span.end)}
            </span>
          </span>
          <span
            aria-hidden
            className="font-mono text-sm text-muted-foreground transition-transform group-open/org:rotate-45 motion-reduce:transition-none"
          >
            +
          </span>
        </summary>
        <div className="flex flex-col gap-4 pb-5 pl-11">
          <p className="text-sm text-muted-foreground">
            {[org.about, org.location].filter(Boolean).join(' · ')}
          </p>
          {org.href ? (
            <a
              href={org.href}
              target="_blank"
              rel="noreferrer"
              className="w-fit font-mono text-xs text-muted-foreground transition-colors hover:text-foreground focus-visible:text-foreground"
            >
              Visit ↗
            </a>
          ) : null}
          {org.roles.map((role, i) => (
            <RoleDetails key={`${role.title}-${role.start}`} role={role} open={i === 0} />
          ))}
        </div>
      </details>
    </li>
  );
}
