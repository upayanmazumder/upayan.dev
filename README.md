<table width="100%">
  <tr>
    <td width="90" align="center" valign="middle">
      <a href="https://upayan.dev">
        <img src="docs/avatar.png" width="72" height="72" alt="Upayan Mazumder" />
      </a>
    </td>
    <td align="center" valign="middle">
      <h1><a href="https://upayan.dev">upayan.dev</a></h1>
      <p>Upayan Mazumder</p>
    </td>
  </tr>
</table>

<p>
  <a href="https://upayan.dev"><img src="https://img.shields.io/badge/website-upayan.dev-14b8a6?style=flat-square" alt="Website" /></a>
  <a href="LICENSE"><img src="https://img.shields.io/github/license/upayanmazumder/upayan.dev?style=flat-square&color=gray" alt="License: MIT" /></a>
  <a href="https://github.com/upayanmazumder/upayan.dev/actions/workflows/api.yml"><img src="https://img.shields.io/github/actions/workflow/status/upayanmazumder/upayan.dev/api.yml?branch=main&label=api&style=flat-square" alt="API Status" /></a>
</p>

---

## Overview

This repository contains the source code for my personal website at [upayan.dev](https://upayan.dev). The project combines my portfolio with a background stats service.

The website displays my projects, verified certificates, and live status tiles. The background service streams my Spotify playback, Discord presence, and computer health metrics to the site.

## Documentation

- [Website Guide and Architecture](app/AGENTS.md)
- [Stats API and PC Health Reporter](api/README.md)
- [Repository Guidelines](AGENTS.md)
- [Security Policy](SECURITY.md)

## Dependency checks

Frontend CI runs `pnpm audit --audit-level high` before lint, type, test, and build checks.
Run this command from `app/`. Keep the security overrides in `app/pnpm-workspace.yaml` and regenerate `app/pnpm-lock.yaml` after an override change.
The current overrides require `cross-spawn` 7.1.1 or later in the 7.x series and `minimatch` 11.0.7 or later in the 11.x series.

## License

This project uses the [MIT License](LICENSE).
