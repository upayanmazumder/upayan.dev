/** Initials of the first two words that start with a letter: "Clueminati ’26" → "CL", "GitHub Org Manager" → "GO". */
export function monogramInitials(name: string): string {
  const words = name
    .replace(/[^\p{L}\p{N}\s]/gu, ' ')
    .split(/\s+/)
    .filter(word => /^\p{L}/u.test(word));
  return (
    words.length > 1 ? words[0]![0]! + words[1]![0]! : (words[0] ?? '').slice(0, 2)
  ).toUpperCase();
}

export const MONOGRAM_CLASS =
  'inline-flex size-4 shrink-0 items-center justify-center rounded-[25%] border border-line-strong bg-surface-2 font-ui text-[0.55em] font-semibold tracking-tight text-muted-foreground';
