import type { DiscordStatus } from './types';

/** Label and dot color per Discord status. */
export const DISCORD_STATUS: Record<DiscordStatus, { label: string; dot: string }> = {
  online: { label: 'Online', dot: 'bg-tint' },
  idle: { label: 'Idle', dot: 'bg-status-idle' },
  dnd: { label: 'Do not disturb', dot: 'bg-status-dnd' },
  offline: { label: 'Offline', dot: 'bg-muted-foreground/50' },
};
