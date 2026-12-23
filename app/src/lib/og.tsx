import { readFile } from 'node:fs/promises';
import { join } from 'node:path';
import type { ReactNode } from 'react';
import { Resvg } from '@resvg/resvg-js';
import satori, { type Font } from 'satori';

export const ogSize = { width: 1200, height: 630 };

const OG_COLORS = {
  background: '#0a0a0a',
  surface: '#111111',
  line: 'rgba(255,255,255,0.08)',
  foreground: '#ededed',
  muted: '#a1a1a1',
  tint: '#a1c2df',
} as const;

/** Static Fontsource files (Satori reads WOFF, not WOFF2 or variable fonts), read at build time. */
const FONT_FILES = {
  display: '@fontsource/montserrat-alternates/files/montserrat-alternates-latin-600-normal.woff',
  body: '@fontsource/red-hat-display/files/red-hat-display-latin-400-normal.woff',
  mono: '@fontsource/red-hat-mono/files/red-hat-mono-latin-400-normal.woff',
} as const;

// The build runs from `app/`, where the packages are installed.
const readFont = (file: string) => readFile(join(process.cwd(), 'node_modules', file));

let fonts: Promise<Font[]> | undefined;

/** The three OG font faces, loaded once per build. */
export function loadOgFonts(): Promise<Font[]> {
  fonts ??= Promise.all([
    readFont(FONT_FILES.display),
    readFont(FONT_FILES.body),
    readFont(FONT_FILES.mono),
  ]).then(([display, body, mono]) => [
    { name: 'Display', data: display, weight: 600, style: 'normal' },
    { name: 'Body', data: body, weight: 400, style: 'normal' },
    { name: 'Mono', data: mono, weight: 400, style: 'normal' },
  ]);
  return fonts;
}

/** Renders an OG card to a PNG response. Pages are prerendered, so this runs only during the build. */
export async function renderOgImage(card: ReactNode): Promise<Response> {
  const svg = await satori(card, { ...ogSize, fonts: await loadOgFonts() });
  const png = new Resvg(svg, { fitTo: { mode: 'width', value: ogSize.width } }).render().asPng();
  return new Response(new Uint8Array(png), { headers: { 'Content-Type': 'image/png' } });
}

interface OgFrameProps {
  /** Small uppercase line above the title, e.g. "Selected work". */
  eyebrow: string;
  title: string;
  description?: string;
  /** Extra content under the description, e.g. metric chips. */
  children?: ReactNode;
}

/** Shared dark card: rails, eyebrow, title, description, domain footer. Font families come from `loadOgFonts`. */
export function OgFrame({ eyebrow, title, description, children }: OgFrameProps) {
  return (
    <div
      style={{
        width: '100%',
        height: '100%',
        display: 'flex',
        position: 'relative',
        background: OG_COLORS.background,
        color: OG_COLORS.foreground,
        fontFamily: 'Body',
      }}
    >
      <div
        style={{
          position: 'absolute',
          top: 0,
          bottom: 0,
          left: 96,
          right: 96,
          borderLeft: `1px solid ${OG_COLORS.line}`,
          borderRight: `1px solid ${OG_COLORS.line}`,
        }}
      />
      <div
        style={{
          display: 'flex',
          flexDirection: 'column',
          justifyContent: 'space-between',
          padding: '72px 144px',
          width: '100%',
        }}
      >
        <div style={{ display: 'flex', flexDirection: 'column', gap: 24 }}>
          <div
            style={{
              fontFamily: 'Mono',
              fontSize: 22,
              letterSpacing: 4,
              textTransform: 'uppercase',
              color: OG_COLORS.tint,
            }}
          >
            {eyebrow}
          </div>
          <div style={{ fontFamily: 'Display', fontSize: 76, lineHeight: 1.05, letterSpacing: -2 }}>
            {title}
          </div>
          {description ? (
            <div style={{ fontSize: 30, lineHeight: 1.35, color: OG_COLORS.muted, maxWidth: 860 }}>
              {description}
            </div>
          ) : null}
          {children}
        </div>
        <div
          style={{
            display: 'flex',
            justifyContent: 'space-between',
            fontFamily: 'Mono',
            fontSize: 22,
            color: OG_COLORS.muted,
          }}
        >
          <span>Upayan Mazumder</span>
          <span>upayan.dev</span>
        </div>
      </div>
    </div>
  );
}

export { OG_COLORS };
