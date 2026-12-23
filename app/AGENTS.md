# Website — Agent Guide

> Coding-agent reference for this repo. Keep it current when adding tools, scripts, or conventions.
>
> Human docs for the website: [docs/website.md](../docs/website.md). Index: [docs/README.md](../docs/README.md).

## Project Overview

Astro 7 site with React 19 islands:

- **Astro** — static-first pages in `src/pages/`; on-demand pages opt out with `export const prerender = false`
- **@astrojs/vercel** — Vercel adapter: one-hour ISR for the home page, Vercel Image Optimization, and the serverless function for DevJourney and `/api/live`
- **@astrojs/react** — islands for interactive UI only, with the React Compiler on
- **Tailwind CSS v4** — utility-first styling through `@tailwindcss/vite`; the site is dark only
- **Astro fonts** — self-hosted Fontsource files, preloaded, with metric-matched fallbacks (`fonts` in `astro.config.mjs`)
- **TanStack Query v5** — the live status poll, shared by every island through one browser `QueryClient`
- **Axios** — HTTP client with typed error normalisation
- **t3-env + Zod v4** — environment validation (`@t3-oss/env-core`)
- **Sonner** — themed toast notifications
- **Shiki + unified** — DevJourney code highlighting and Markdown rendering on the server
- **Satori + resvg** — Open Graph images rendered at build time
- **Vitest + Testing Library** — unit and component tests
- **ESLint + Prettier** — linting and formatting enforced in CI and pre-commit

---

## Directory Structure

```
astro.config.mjs        # Rendering, ISR, redirects, image sizes, and fonts
vercel.json             # Tells Vercel this is an Astro project
scripts/                # preview.mjs (serve .vercel/output locally), smoke.mjs (route checks)
src/
  env.ts                # Server environment — import here, never read process.env directly
  pages/                # Routes. Files that are not routes do not belong here (tests included)
  layouts/
    BaseLayout.astro    # <head> (title, description, canonical, Open Graph, JSON-LD, fonts) and page shell
  server/               # Logic behind endpoints (live proxy, llms.txt, robots, sitemap, manifest, OG cards)
  components/
    shell/              # Section.astro, NotFound.astro
    ui/                 # BrandIcon.astro, Logo.astro, Monogram.astro; brand-icon.tsx for islands
    home/ footer/ ...   # Astro sections; *.tsx files in them are islands
  api/                  # HTTP layer (axios client, errors, stats API client)
  lib/
    seo.ts              # Canonical URLs and JSON-LD builders
    images.ts           # Vercel Image Optimization URLs for files in public/
    og.tsx              # Open Graph card frame and renderer
    query.ts            # makeQueryClient(), getQueryClient(), createQueryKeys()
    utils.ts            # cn() — clsx + tailwind-merge
  styles/globals.css    # Tailwind entry, design tokens, global rules
  hooks/ schemas/ utils/ constants/ types/
  test/setup.ts         # Vitest global setup (@testing-library/jest-dom)
```

Feature-specific hooks, types, and helpers should be colocated with their feature. Use `src/hooks/`, `src/types/`, and `src/schemas/` only for cross-cutting concerns used in three or more places.

---

## Commands

| Script              | What it does                 |
| ------------------- | ---------------------------- |
| `pnpm dev`          | Start the Astro dev server   |
| `pnpm build`        | Production build (Vercel)    |
| `pnpm preview`      | Serve the build locally      |
| `pnpm smoke`        | Check built routes and SEO   |
| `pnpm lint`         | ESLint                       |
| `pnpm lint:fix`     | ESLint with auto-fix         |
| `pnpm format`       | Prettier write               |
| `pnpm format:check` | Prettier check (used in CI)  |
| `pnpm type-check`   | `astro check` (TS and Astro) |
| `pnpm test`         | Vitest run (single pass)     |
| `pnpm test:watch`   | Vitest in watch mode         |

---

## Conventions

### Modular Code

The single most important structural rule: **one concern per file**.

- A component renders. A hook manages state or side effects. A lib function transforms data. Never mix.
- If a component file exceeds ~150 lines, it is doing too much — extract.
- Logic that isn't directly tied to rendering belongs in a `use*` hook next to the component, or in `src/hooks/` if reused across three or more places.
- Shared pure functions go in `src/lib/`. Do not colocate data-transform logic inside components.
- New UI variants → add to the existing `cva()` call, not a new component.
- Prefer composing small components over branching inside a large one.

### Comments

- Comment **why**, not what. Code shows what; the comment explains the non-obvious decision behind it.
- No commented-out code — delete it, git has history.
- No multiline comments. Inline single-line comments only when the intent cannot be expressed in the code itself.

### TypeScript

- Use `interface` for object shapes and component props. Reserve `type` for unions and aliases.
- Always use `import type` for type-only imports. Enforced by ESLint (`consistent-type-imports`).
- `any` is banned. Use `unknown` and narrow.
- No explicit return types on components — let inference handle it. Explicit return types on exported `lib/` functions only.
- Use Zod v4 top-level APIs: `z.email()`, `z.url()`, `z.uuid()`. Avoid deprecated `ZodTypeAny` — use `ZodType`.

### Imports

Prettier auto-sorts on every format pass. The enforced order is:

```
react / react-dom
astro and astro:*

<third-party packages>

@/* (internal absolute)

./relative
```

Blank lines between each group are auto-inserted — do not add them by hand.

### Tailwind

- `prettier-plugin-tailwindcss` auto-sorts utility classes on format. Never sort by hand.
- Use `cn()` for conditional or merged class strings.
- Use `cva()` for components with variant axes.
- CSS variables for design tokens live in `src/styles/globals.css` — do not inline raw colours.

### Components

- Static UI is an Astro component (`PascalCase.astro`, `interface Props`, `class` prop). Default to Astro.
- React only for genuinely interactive UI, used as an island with a `client:*` directive in an `.astro` file. Prefer `client:visible` (with a `rootMargin`) or `client:idle`; use `client:load` only for above-the-fold controls. React files are `kebab-case.tsx` with named exports.
- Island props must be serializable. An island cannot contain another island; compose islands in `.astro` files.
- There are no global React providers. Islands are separate React roots: share state through modules (`getQueryClient()`, sonner's `toast`), not context.
- A small behaviour that needs no React state (e.g. `ExpandableList`) is a `<script>` in its Astro component.
- Logic shared by an Astro component and an island goes in a `.ts` file next to them (e.g. `ui/monogram.ts`).
- Internal page links that are likely next get `data-astro-prefetch`.

### Environment Variables

- Never read `process.env` directly. Import from `@/env` to get type-safe, validated values. `@/env` is server only: islands must not import it.
- `API_URL` is read at request time by on-demand routes and at build time by prerendered pages. `SITE_URL` sets canonical URLs.
- Set `SKIP_ENV_VALIDATION=true` in CI to bypass validation without supplying real secrets.

### HTTP / API

- Use `api` from `@/api` for all HTTP calls. Use `createApiClient(url)` for server-side internal URLs.
- Use `request({ ..., schema })` for zod-validated typed responses.
- All rejections from `api` are normalised to `ApiError`. Check with `isApiError(err)`.

### Data Fetching (TanStack Query)

- Define query keys with `createQueryKeys(entity)` from `@/lib/query`. Colocate the result with the feature's API module.
- Islands pass `getQueryClient()` as the second argument to `useQuery`, so islands on one page share one cache and one poll.
- Server data for pages is fetched in Astro frontmatter and passed down as props.
- The TanStack Query ESLint plugin (`@tanstack/eslint-plugin-query`) enforces exhaustive query keys.

### Forms

- Use `useZodForm(schema, options?)` from `@/hooks/use-zod-form` — wires RHF + `zodResolver`.
- Colocate feature form schemas with the feature. Only cross-cutting primitives go in `src/schemas/`.
- Submit handler: validated data → `api`/`request` call → `toast.success/error`.

### Notifications (Sonner)

- Import `toast` from `sonner` and call directly. No wrapper needed.
- The `<Toaster client:idle />` island in `BaseLayout.astro` handles positioning, theming, and stacking.

### URL State

- The certificate filter keeps `?group=` in the URL with `useGroupParam` (`useSyncExternalStore`), so the prerendered HTML and the first client render match.

### SEO

- Every page passes `title`, `description`, `path`, and `image` to `BaseLayout`, which writes the canonical URL, Open Graph and Twitter tags, and JSON-LD.
- Build JSON-LD with `src/lib/seo.ts`; give nodes `@id`s and reference the person and website by id.
- Each page has exactly one `h1`. `pnpm smoke` checks this and the head tags.

### Images

- Files stay in `public/`. Use `fixedImage`, `responsiveImage`, or `imageUrl` from `@/lib/images` with an explicit `width` and `height` on the element; production builds route them through Vercel Image Optimization at the widths in `src/lib/image-widths.mjs`.

---

## Theming

The site is dark only. `BaseLayout.astro` puts `.dark` on `<html>`, and `globals.css` sets `color-scheme: dark`.

---

## Motion

There is no animation library, smooth-scroll library, page transition, or preloader. Motion is limited to interaction feedback (hover and focus colour, `<details>` expand and collapse, the `tw-animate-css` enter on the certificate lightbox) and the scroll-linked footer wordmark, which `components/footer/wordmark.tsx` drives through a `--p` custom property while it is near the viewport. Pair every transition or animation with `motion-reduce:` overrides. CSS `scroll-behavior: smooth` applies only under `prefers-reduced-motion: no-preference`.

Brand icons and logos stay gray until their interactive container is hovered or focused. `BrandIcon` emits `data-brand` with a `--brand` colour and `Logo` emits `data-mono` (opt out with `mono={false}`); the unlayered rules at the end of `globals.css` colour them when an ancestor `a`, `button`, `summary`, or `[data-hover-scope]` is hovered or focused. Mark non-link rows that should trigger it with `data-hover-scope`.

Import brand icons through `src/components/ui/brand-paths.ts` (curated named imports from `simple-icons`). Never `import * as` from `simple-icons`.

### Activity gating

Loops, intervals, rAF callbacks, pointer listeners, and polling must stop when offscreen or the tab is hidden. Use the hooks in `src/hooks/use-active.ts`:

- `usePageVisible()` — true when `document.visibilityState` is `'visible'`.
- `useInViewport(ref, rootMargin?)` — true when the element is near the viewport (default 200 px margin).
- `useActive(ref, rootMargin?)` — both conditions combined.

`useNow(since, intervalMs, enabled)` in `components/home/_top/live/use-now.ts` accepts an `enabled` flag driven by `useActive`.

Below-the-fold islands hydrate with `client:visible` and a `rootMargin`, so their server-rendered HTML stays in place until their code loads near the viewport. Keep the server render the same height as the interactive view.

## Testing

- Tests live next to their source in `__tests__/` subdirectories.
- Setup file: `src/test/setup.ts` — imports jest-dom matchers and registers `afterEach(cleanup)`.
- Import `describe`, `it`, `expect`, etc. explicitly from `vitest`.
- Use `@testing-library/react` for component tests; `@testing-library/user-event` for interactions.
- **What to test:** unit tests for all `lib/`, `api/`, `schemas/`, and `utils/` utilities; component tests for interactive components (state, events, ARIA). Skip pure layout/presentational components.
- Test behaviour, not implementation. Assert roles, labels, and states — not class strings or style values.
- Set `SKIP_ENV_VALIDATION=true` when running tests that transitively import `@/env` or `@/api/client`.

---

## Commit Messages

[Conventional Commits](https://www.conventionalcommits.org/) are enforced by the root `.husky/commit-msg` hook when `app/` files are staged.

```
<type>(<scope>): <description>

feat(auth): add OAuth provider
fix(button): correct disabled state focus ring
ci: add release workflow
```

Allowed types: `build`, `chore`, `ci`, `docs`, `feat`, `fix`, `perf`, `refactor`, `revert`, `style`, `test`.
Scope is optional, lowercase, single word.

---

## CI

The active workflows live at the repository root in `.github/workflows/`.

| File                 | Trigger                            | Checks                                                           |
| -------------------- | ---------------------------------- | ---------------------------------------------------------------- |
| `frontend-check.yml` | Every PR and app changes on `main` | Install, audit, lint, format, type-check, test, build, and smoke |
| `api.yml`            | Every PR and API changes on `main` | Rust checks, then publish only on `main`                         |

The root `.husky/pre-commit` hook formats staged frontend files. Other repository files do not use frontend hooks. CI uses `SKIP_ENV_VALIDATION=true` and does not install Husky hooks.

---

## Pull Requests

Use the root PR template (`.github/pull_request_template.md`). Every frontend PR must:

- Tick the correct type
- State what changed and why in 1–2 sentences
- Pass `pnpm lint && pnpm test` locally before opening
- Keep each file/component to a single concern
