---
type: Reference
title: Third-party material
description: Where the code, fonts, icons and images Logbook ships come from, their licences, and what is still unconfirmed.
tags: [licences, copyright]
---

# Third-party material

Checked 2026-12-30. This is a record of what was found, not legal advice.

| Material | Source | Licence | Status |
|---|---|---|---|
| Rust crates in the Windows exe | crates.io, listed in `app/THIRD_PARTY_NOTICES.txt` | Mostly MIT or Apache-2.0; no GPL, LGPL or AGPL | Texts ship in the exe |
| `option-ext` | crates.io | MPL-2.0 | Used unmodified; the notices link its source |
| IBM Plex Sans, JetBrains Mono | `app/assets/fonts`, and Fontsource packages on the site | SIL OFL 1.1 | Texts ship in the exe |
| Lucide icons | `gpui-kit-assets` | ISC, part MIT (Feather) | Text ships in the exe |
| App icons, `app/assets/icons` | No source recorded in the repo | Unconfirmed | Owner to confirm they were drawn for Logbook |
| App icon, `app/app-icon.svg` | No source recorded in the repo | Unconfirmed | Owner to confirm |
| Screenshots | `pnpm screenshots`, made-up sessions | Logbook's own | Fine |

## Keeping the notices current

`pnpm notices` rewrites `app/THIRD_PARTY_NOTICES.txt` from the crates linked for `x86_64-pc-windows-msvc`. Run it after a
dependency change: CI fails if the file is out of date, including on Dependabot's Cargo PRs. The Release workflow runs it
before building too, so an installer always carries the list for its own build. It stops on a crate that states no licence.

## Names

GitHub Copilot and Claude Code are named only to say what Logbook reads. Logbook is not made or endorsed by GitHub or
Anthropic.

"Logbook" is a common word that other software uses too. The closest found was `Ragulsundaram/agent-logbook` on GitHub, an
editor extension that also searches and resumes coding-agent sessions. No trademark register was searched.
