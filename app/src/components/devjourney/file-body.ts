import type { RepoFile } from './contents';
import { fileKind } from './paths';

// Highlighting very large files on the server is slow and unreadable in the browser.
const MAX_PREVIEW_BYTES = 256 * 1024;

export type FileBody =
  | { kind: 'image' }
  | { kind: 'markdown'; text: string }
  | { kind: 'text'; text: string }
  | { kind: 'download'; reason: string };

/** What the file pane shows for `file`: an image, rendered Markdown, highlighted text, or a download. */
export function bodyFor(file: RepoFile): FileBody {
  const kind = fileKind(file.name);
  if (kind === 'image') return { kind: 'image' };
  if (kind === 'binary')
    return { kind: 'download', reason: 'This file type cannot be shown here.' };
  if (file.size > MAX_PREVIEW_BYTES || file.encoding !== 'base64' || file.content === undefined) {
    return { kind: 'download', reason: 'This file is too large to preview.' };
  }
  const bytes = Buffer.from(file.content, 'base64');
  if (bytes.subarray(0, 8000).includes(0)) {
    return { kind: 'download', reason: 'This file is binary and cannot be shown here.' };
  }
  const text = bytes.toString('utf8');
  return kind === 'markdown' ? { kind: 'markdown', text } : { kind: 'text', text };
}
