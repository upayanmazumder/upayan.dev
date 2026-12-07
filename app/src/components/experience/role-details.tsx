import type { Role } from '@/data/types';
import { formatPeriod } from '@/utils';

/** A role's title and period; roles with points disclose them in a native `details`. */
export function RoleDetails({ role, open }: { role: Role; open: boolean }) {
  const heading = (
    <span className="flex flex-col gap-0.5">
      <span className="font-ui text-sm font-semibold text-foreground">{role.title}</span>
      <span className="font-mono text-xs text-muted-foreground">
        {formatPeriod(role.start, role.end)}
      </span>
    </span>
  );

  if (!role.points?.length) return <div>{heading}</div>;

  return (
    <details open={open} className="group/role">
      <summary className="flex cursor-pointer list-none items-start justify-between gap-3 rounded-md [&::-webkit-details-marker]:hidden">
        {heading}
        <span
          aria-hidden
          className="font-mono text-sm text-muted-foreground transition-transform group-open/role:rotate-45 motion-reduce:transition-none"
        >
          +
        </span>
      </summary>
      <ul className="flex flex-col gap-1.5 pt-3 text-sm text-muted-foreground">
        {role.points.map(point => (
          <li
            key={point}
            className="relative pl-4 before:absolute before:top-[0.6em] before:left-0 before:h-px before:w-2 before:bg-line-strong"
          >
            {point}
          </li>
        ))}
      </ul>
    </details>
  );
}
