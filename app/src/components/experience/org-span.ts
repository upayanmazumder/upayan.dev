import type { MonthDate, Role } from '@/data/types';

/** Earliest start to latest end (null = present) across an org's roles. */
export function orgSpan(roles: Role[]): { start: MonthDate; end: MonthDate | null } {
  const start = roles.map(r => r.start).sort()[0]!;
  const end = roles.some(r => r.end === null)
    ? null
    : roles
        .map(r => r.end!)
        .sort()
        .at(-1)!;
  return { start, end };
}
