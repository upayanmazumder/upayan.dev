/** Display-only payload served by `/api/live`. `null` providers are unavailable. */
export interface LiveResponse {
  spotify: LiveSpotify | null;
  discord: LiveDiscord | null;
  pc: LivePc | null;
}

export interface LiveTrack {
  title: string;
  artists: string[];
  album: string | null;
  art: string | null;
  url: string | null;
  durationMs: number | null;
}

export type LiveSpotify =
  | {
      state: 'playing';
      track: LiveTrack;
      /** Track position at `measuredAt`. */
      progressMs: number | null;
      /** Unix ms when the stats API read the player; progress extrapolates from here. */
      measuredAt: number;
    }
  | { state: 'paused'; track: LiveTrack }
  | { state: 'recent'; track: LiveTrack; playedAt: string | null }
  | { state: 'idle' };

export type DiscordStatus = 'online' | 'idle' | 'dnd' | 'offline';

export interface LiveDiscord {
  status: DiscordStatus;
  activity: { verb: string; name: string; detail: string | null } | null;
}

export interface LivePc {
  online: boolean;
  /** Unix seconds of the last report. */
  lastSeen: number;
  uptimeSeconds: number;
  cpuPercent: number;
  memory: { used: number; total: number };
  /** Present only when the PC reports an allowlisted Zed workspace. */
  zed: LiveZed | null;
}

export interface LiveZed {
  workspace: string;
  file: string;
  /** Session length in seconds at `lastActiveAt`. */
  activeSeconds: number;
  /** Unix seconds of the last observed editing. */
  lastActiveAt: number;
  /** Zed is open on this file right now; false means the fields describe the last session. */
  active: boolean;
}
