import { createEnv } from '@t3-oss/env-core';
import * as z from 'zod';

/** Server settings. Never import this from an island: `API_URL` must not reach the browser. */
export const env = createEnv({
  server: {
    /** Base URL of the Rust stats API. Optional: live sections show "unavailable" without it. */
    API_URL: z.url().optional(),
    /** Canonical site origin for metadata and preview images. */
    SITE_URL: z.url(),
  },
  runtimeEnv: {
    API_URL: process.env.API_URL,
    // Default lives here, not in zod, so it also applies when SKIP_ENV_VALIDATION is set (CI).
    SITE_URL: process.env.SITE_URL || 'https://upayan.dev',
  },
  emptyStringAsUndefined: true,
  skipValidation: !!process.env.SKIP_ENV_VALIDATION,
});
