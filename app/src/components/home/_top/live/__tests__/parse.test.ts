import { describe, expect, it } from 'vitest';

import { toLiveResponse } from '../parse';

const track = { title: 'Inaam', artists: ['Anuv Jain'], duration: 257_177 };

const pc = (zed: Record<string, unknown>, online = true) => ({
  online,
  lastSeen: 1_000,
  stats: {
    cpu_percent: 2,
    memory_used_bytes: 1,
    memory_total_bytes: 2,
    uptime_seconds: 60,
    zed: { workspace: 'site', file: 'main.rs', active_seconds: 52, ...zed },
  },
});

describe('toLiveResponse', () => {
  it('anchors playing progress to when the API read the player', () => {
    const live = toLiveResponse({
      spotify: { playback: { isPlaying: true, progress: 112_014, fetchedAt: 5_000, track } },
      discord: null,
      pc: null,
    });
    expect(live.spotify).toMatchObject({
      state: 'playing',
      progressMs: 112_014,
      measuredAt: 5_000,
    });
  });

  it('shows a paused current track instead of an older recent play', () => {
    const live = toLiveResponse({
      spotify: {
        playback: { isPlaying: false, progress: 3_000, fetchedAt: 5_000, track },
        recent: [{ playedAt: '2026-12-07T10:00:00Z', track: { title: 'Older', artists: [] } }],
      },
      discord: null,
      pc: null,
    });
    expect(live.spotify).toMatchObject({ state: 'paused', track: { title: 'Inaam' } });
  });

  it('reports a closed editor session as inactive with its own end time', () => {
    const live = toLiveResponse({
      spotify: null,
      discord: null,
      pc: pc({ is_active: false, last_active_at: 400 }),
    });
    expect(live.pc?.zed).toMatchObject({ active: false, lastActiveAt: 400, activeSeconds: 52 });
  });

  it('treats editor activity from a machine that stopped reporting as inactive', () => {
    const live = toLiveResponse({
      spotify: null,
      discord: null,
      pc: pc({ is_active: true, last_active_at: 1_000 }, false),
    });
    expect(live.pc?.zed?.active).toBe(false);
  });
});
