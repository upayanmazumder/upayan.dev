import { act, renderHook } from '@testing-library/react';
import { afterEach, describe, expect, it } from 'vitest';

import { useGroupParam } from '../use-group-param';

const groups = ['VIT', 'GitHub'] as const;

describe('useGroupParam', () => {
  afterEach(() => window.history.replaceState(null, '', '/'));

  it('reads a known group from the URL and ignores unknown ones', () => {
    window.history.replaceState(null, '', '/certificates?group=GitHub');
    expect(renderHook(() => useGroupParam(groups)).result.current[0]).toBe('GitHub');
    window.history.replaceState(null, '', '/certificates?group=Nope');
    expect(renderHook(() => useGroupParam(groups)).result.current[0]).toBeNull();
  });

  it('writes the filter to the URL without adding history entries', () => {
    window.history.replaceState(null, '', '/certificates');
    const { result } = renderHook(() => useGroupParam(groups));
    const length = window.history.length;
    act(() => result.current[1]('VIT'));
    expect(result.current[0]).toBe('VIT');
    expect(window.location.search).toBe('?group=VIT');
    act(() => result.current[1](null));
    expect(window.location.search).toBe('');
    expect(window.history.length).toBe(length);
  });
});
