import { useCallback, useSyncExternalStore } from 'react';

const PARAM = 'group';
const listeners = new Set<() => void>();

function subscribe(onChange: () => void) {
  listeners.add(onChange);
  window.addEventListener('popstate', onChange);
  return () => {
    listeners.delete(onChange);
    window.removeEventListener('popstate', onChange);
  };
}

/**
 * The `?group=` filter, kept in the URL so a filtered view can be shared. The server and the first
 * client render see no filter, so hydration matches the prerendered page; then the URL value applies.
 * Unknown values read as no filter. Changes replace the history entry without scrolling.
 */
export function useGroupParam<T extends string>(groups: readonly T[]) {
  const read = () => {
    const value = new URLSearchParams(window.location.search).get(PARAM);
    return groups.find(group => group === value) ?? null;
  };
  const group = useSyncExternalStore(subscribe, read, () => null);

  const setGroup = useCallback((next: T | null) => {
    const url = new URL(window.location.href);
    if (next) url.searchParams.set(PARAM, next);
    else url.searchParams.delete(PARAM);
    window.history.replaceState(window.history.state, '', url);
    for (const listener of listeners) listener();
  }, []);

  return [group, setGroup] as const;
}
