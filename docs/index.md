---
okf_version: "0.3"
title: Logbook docs
description: Engine architecture, plans, decisions and the release process for Logbook, the desktop app for finding and resuming coding-agent sessions.
---

# Logbook docs

## Reference

* [Engine architecture](architecture.md) - How sessions get from an agent's files into the index and onto the screen, and what adding an agent takes.
* [Third-party material](third-party.md) - Where the code, fonts, icons and images Logbook ships come from, their licences, and what is still unconfirmed.

## Process

* [Releasing](RELEASING.md) - How a release is cut and built, how the in-app updater and its signing key work, and the one-time setup.

## Plans and decisions

* [Plan: more agents, and what comes after](PLAN.md) - Phases for reading more coding agents, how the GPUI app replaced the web UI, ideas for later, and the decisions made.

## Earlier web UI

The app is GPUI now and the web front end is gone (see "GPUI is the app" in the plan). These two documents describe it.

* [Rust API + React Web App Migration Implementation Plan](superpowers/plans/2026-07-15-rust-api-react-web-migration.md) - Task-by-task plan from 2026-07-15 for turning the Rust terminal app into a local web app with a React front end.
* [UI Redesign - Linear aesthetic, Ctrl+K palette, dark mode, PWA](superpowers/specs/2026-07-15-ui-redesign-design.md) - Design from 2026-07-15 for restyling the React web front end, with a command palette and an installable PWA.

## Outside this bundle

* [README](../README.md) - What Logbook does, folder layout, running it and its environment variables.
* [App README](../app/README.md) - What the GPUI app has, its code layout, and trying it on made-up sessions.
* [Product](../PRODUCT.md) - Who Logbook is for, positioning and principles.
* [Changelog](../CHANGELOG.md) - User-visible changes per version.
* [Site design](../site/DESIGN.md) - The marketing site's design choices.
