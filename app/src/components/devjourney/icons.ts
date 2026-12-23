import {
  File,
  FileArchive,
  FileAudio,
  FileBraces,
  FileCode,
  FileCog,
  FileImage,
  FileSpreadsheet,
  FileTerminal,
  FileText,
  FileVideo,
  Folder,
  Link2,
  Package,
} from '@lucide/astro';

import type { RepoEntry } from './contents';
import { extensionOf } from './paths';

type Icon = typeof File;

const ICON_BY_EXTENSION: Record<string, Icon> = {
  md: FileText,
  mdx: FileText,
  txt: FileText,
  pdf: FileText,
  rst: FileText,
  png: FileImage,
  jpg: FileImage,
  jpeg: FileImage,
  gif: FileImage,
  webp: FileImage,
  svg: FileImage,
  avif: FileImage,
  ico: FileImage,
  json: FileBraces,
  ipynb: FileBraces,
  yml: FileCog,
  yaml: FileCog,
  toml: FileCog,
  ini: FileCog,
  env: FileCog,
  lock: FileCog,
  sh: FileTerminal,
  bash: FileTerminal,
  zsh: FileTerminal,
  ps1: FileTerminal,
  bat: FileTerminal,
  csv: FileSpreadsheet,
  xlsx: FileSpreadsheet,
  tsv: FileSpreadsheet,
  zip: FileArchive,
  gz: FileArchive,
  tar: FileArchive,
  rar: FileArchive,
  '7z': FileArchive,
  jar: FileArchive,
  mp3: FileAudio,
  wav: FileAudio,
  ogg: FileAudio,
  mp4: FileVideo,
  mov: FileVideo,
  webm: FileVideo,
};

/** Lucide icon for a repository entry. */
export function iconFor(entry: Pick<RepoEntry, 'name' | 'type'>): Icon {
  if (entry.type === 'dir') return Folder;
  if (entry.type === 'submodule') return Package;
  if (entry.type === 'symlink') return Link2;
  const extension = extensionOf(entry.name);
  return ICON_BY_EXTENSION[extension] ?? (extension ? FileCode : File);
}
