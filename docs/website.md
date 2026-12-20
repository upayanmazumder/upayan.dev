# Website
[Docs](README.md) / Website

The website is an [Astro](https://astro.build) site in `app/`. Pages are static HTML. React runs only in the interactive parts ("islands"): the live status, the contribution calendar, the certificate gallery, the copy buttons, the clocks, the footer wordmark, and the toast.

## Pages

| Route | Page | Rendering |
| --- | --- | --- |
| `/` | Home page: work, experience, projects, open source, communities, stack, live status, and contact. | On demand, cached by Vercel for one hour (ISR), because the GitHub calendar changes between deploys. |
| `/projects/[slug]` | One case-study page for each of the three selected projects: Papers, VCAP, and Kargo. | Prerendered. |
| `/certificates` | Certificate gallery. You can filter it by issuer with `?group=`. | Prerendered. |
| `/devjourney/[...path]` | "Every piece of code I wrote while learning, browsable here." Each folder and each file has its own page. `/devjourney?path=…` redirects to the new URL. | On demand on every request. |
| `/api/live` | Same-origin live status that the browser polls. | On demand, 5-second shared cache. |
| `/llms.txt`, `/robots.txt`, `/sitemap.xml`, `/manifest.webmanifest` | Site summary for language models, crawler rules, sitemap, and web app manifest. | Prerendered. |
| `/opengraph-image.png`, `/certificates/opengraph-image.png`, `/devjourney/opengraph-image.png`, `/projects/[slug]/opengraph-image.png` | Social preview cards. | Prerendered with Satori. |
| `/p`, `/p/*`, `/contact` | Permanent redirects from the previous site. | Redirects. |

The routes are in `app/src/pages/`. Route logic that tests cover is in `app/src/server/`.

## SEO

Every page sets its own title, description, canonical URL, Open Graph and Twitter card tags, and JSON-LD structured data (`app/src/lib/seo.ts`). The home page describes the person, the website, and the profile page. Project pages add the case study and its source repositories. Certificates, DevJourney folders, and DevJourney files add their own item types and breadcrumbs. The 404 page and an unavailable DevJourney page are `noindex`.

## Edit the content

All site text is in these files in `app/src/data/`: `profile.ts`, `projects.ts`, `experience.ts`, `certificates.ts`, `stack.ts`, and `site.ts`. Images are in `app/public/`. Production builds resize them through Vercel Image Optimization (`app/src/lib/images.ts`).

## Run it locally

Run these commands from `app/`:

```sh
pnpm install --frozen-lockfile
API_URL=http://127.0.0.1:8080 pnpm dev
```

Without `API_URL`, the live sections show an unavailable state.

To check a production build, run `pnpm build`, then `pnpm preview`.

## Settings

`app/example.env` shows the two settings.

- `API_URL`: the base URL of the stats API. Only the server reads it. It is optional.
- `SITE_URL`: the site origin for canonical URLs, metadata, and preview images. The default is `https://upayan.dev`.

## Deploy

Vercel builds the website from the `app` root directory with the Astro adapter (`app/vercel.json` sets the framework). The Vercel project is `upayan-dev`. Production uses `API_URL=https://api.upayan.dev`.

Code conventions: [app/AGENTS.md](../app/AGENTS.md).
