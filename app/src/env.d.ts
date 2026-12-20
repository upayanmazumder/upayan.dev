interface ImportMetaEnv {
  /** Set to `off` to serve images from public/ as is in a production build (local previews). */
  readonly PUBLIC_IMAGE_OPTIMIZATION?: string;
}

interface ImportMeta {
  readonly env: ImportMetaEnv;
}
