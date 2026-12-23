import * as z from 'zod';

const releaseSchema = z.object({ tag_name: z.string().min(1) });
const RELEASE_URL = 'https://api.github.com/repos/upayanmazumder/upayan.dev/releases/latest';
/** GitHub allows 60 unauthenticated calls an hour per IP, so one instance asks at most once an hour. */
const TTL_MS = 3_600_000;

let cached: { tag: string | null; at: number } | undefined;

export async function fetchLatestTag(fetchImpl: typeof fetch = fetch): Promise<string | null> {
  try {
    const response = await fetchImpl(RELEASE_URL, {
      headers: { Accept: 'application/vnd.github+json' },
      signal: AbortSignal.timeout(5000),
    });
    if (!response.ok) return null;
    const release = releaseSchema.safeParse(await response.json());
    return release.success ? release.data.tag_name : null;
  } catch {
    return null;
  }
}

/** `fetchLatestTag` shared by every page a build or server instance renders within the hour. */
export async function getLatestTag(now = Date.now()): Promise<string | null> {
  if (cached && now - cached.at < TTL_MS) return cached.tag;
  const tag = await fetchLatestTag();
  cached = { tag, at: now };
  return tag;
}
