import { getContents, type Contents, type RepoEntry } from './contents';
import { parentOf } from './paths';

const README = /^readme\.(md|markdown)$/i;

export interface ExplorerData {
  path: string;
  contents: Exclude<Contents, { status: 'missing' }>;
  /** Entries of the parent folder for the side tree; `null` at the root or when unavailable. */
  siblings: RepoEntry[] | null;
  /** The folder's README, decoded, when it has one. */
  readme: { entry: RepoEntry; source: string; downloadUrl: string | null } | null;
}

async function siblingsOf(path: string): Promise<RepoEntry[] | null> {
  // At the root the content pane already lists everything, so the tree would only repeat it.
  if (!path) return null;
  const parent = await getContents(parentOf(path));
  return parent.status === 'dir' ? parent.entries : null;
}

async function readmeOf(entries: RepoEntry[]): Promise<ExplorerData['readme']> {
  const entry = entries.find(item => item.type === 'file' && README.test(item.name));
  if (!entry) return null;
  const readme = await getContents(entry.path);
  if (readme.status !== 'file' || readme.file.encoding !== 'base64' || !readme.file.content)
    return null;
  return {
    entry,
    source: Buffer.from(readme.file.content, 'base64').toString('utf8'),
    downloadUrl: readme.file.download_url,
  };
}

/**
 * Everything one DevJourney page shows; the parent folder and README load alongside each other.
 * `null` when the path does not exist in the repository.
 */
export async function loadExplorer(path: string): Promise<ExplorerData | null> {
  const contents = await getContents(path);
  if (contents.status === 'missing') return null;
  if (contents.status === 'unavailable') return { path, contents, siblings: null, readme: null };
  const [siblings, readme] = await Promise.all([
    siblingsOf(path),
    contents.status === 'dir' ? readmeOf(contents.entries) : null,
  ]);
  return { path, contents, siblings, readme };
}
