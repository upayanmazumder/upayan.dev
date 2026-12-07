import { Section } from '@/components/shell/section';

import { NowGrid } from './_top/live/now-grid';

/** Live tiles from my machine, editor, Discord, and Spotify. */
export function Now() {
  return (
    <Section id="now" title="Now" lead="Live from my machine, editor, Discord, and Spotify.">
      <NowGrid />
    </Section>
  );
}
