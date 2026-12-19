# Website
[Docs](README.md) / Website

## Pages

| Route | Page |
| --- | --- |
| `/` | Home page: work, experience, projects, open source, communities, stack, live status, and contact. |
| `/projects/[slug]` | One case-study page for each of the three selected projects: Papers, VCAP, and Kargo. |
| `/certificates` | Certificate gallery. You can filter it by issuer. |
| `/devjourney/[[...path]]` | "Every piece of code I wrote while learning, browsable here." Each folder and each file has its own page. |
| `/api/live` | Same-origin live status that the browser polls. |
| `/llms.txt` | Site summary for language models. |

The route folders are in `app/src/app/`.

## Edit the content

All site text is in these files in `app/src/data/`: `profile.ts`, `projects.ts`, `experience.ts`, `certificates.ts`, `stack.ts`, and `site.ts`. Images are in `app/public/`.

## Run it locally

Run these commands from `app/`:

```sh
pnpm install --frozen-lockfile
API_URL=http://127.0.0.1:8080 pnpm dev
```

Without `API_URL`, the live sections show an unavailable state.

## Settings

`app/example.env` shows the two settings.

- `API_URL`: the base URL of the stats API. Only the server reads it. It is optional.
- `NEXT_PUBLIC_SITE_URL`: the site origin for metadata and preview images. The default is `https://upayan.dev`.

## Deploy

Vercel builds the website from the `app` root directory. The Vercel project is `upayan-dev`. Production uses `API_URL=https://api.upayan.dev`.

Code conventions: [app/AGENTS.md](../app/AGENTS.md).
