import { Logo } from '@/components/ui/brand-icon';
import type { Organization } from '@/data/types';
import { cn } from '@/lib/utils';
import { formatPeriod } from '@/utils';

import { orgSpan } from './org-span';
import { RoleDetails } from './role-details';

/** An organization with its roles on a hairline rail; the newest role starts open. */
export function OrgEntry({ org }: { org: Organization }) {
  const span = org.roles.length > 1 ? orgSpan(org.roles) : null;
  return (
    <li className="flex flex-col gap-5">
      <header data-hover-scope className="flex items-start gap-4">
        <Logo name={org.name} src={org.logo} size={40} className="size-10" />
        <div className="flex min-w-0 flex-1 flex-col gap-0.5">
          <h3 className="text-base font-semibold">
            {org.href ? (
              <a
                href={org.href}
                target="_blank"
                rel="noreferrer"
                className="underline-offset-4 hover:underline"
              >
                {org.name}
              </a>
            ) : (
              org.name
            )}
          </h3>
          <p className="text-sm text-muted-foreground">
            {[org.about, org.location].filter(Boolean).join(' · ')}
          </p>
          {span ? (
            <p className="font-mono text-xs text-muted-foreground">
              {formatPeriod(span.start, span.end)}
            </p>
          ) : null}
        </div>
      </header>
      <ol className="relative ml-5 flex flex-col gap-5 border-l border-line pl-7">
        {org.roles.map((role, i) => (
          <li key={`${role.title}-${role.start}`} className="relative">
            <span
              aria-hidden
              className={cn(
                'absolute top-1.5 -left-7 size-2 -translate-x-1/2 rounded-full',
                role.end === null ? 'bg-tint' : 'border border-line-strong bg-background'
              )}
            />
            <RoleDetails role={role} open={i === 0} />
          </li>
        ))}
      </ol>
    </li>
  );
}
