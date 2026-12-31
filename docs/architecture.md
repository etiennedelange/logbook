---
type: Architecture
title: Engine architecture
description: How sessions get from an agent's files into the index and onto the screen, and what adding an agent takes.
tags: [core, indexing, search]
generated: { by: "claude-code/2.1.358", at: "2026-12-30T07:28:21Z" }
---

# Engine architecture

The [README](../README.md#layout) lists the folders, and [the app's README](../app/README.md#layout) covers how the GPUI
code is laid out. This page covers `core/` and how the app uses it.

## From files to screen

1. **Sources** (`core/src/source/`) find and read each agent's sessions. The indexer and service only use the `Source` trait.
2. **The indexer** (`indexer.rs`) asks each source for its sessions and compares each one's fingerprint (path, size and
   modified time of its files) with the index. Only changed sessions are read, across all cores.
3. **The index** (`index.rs`) lives in memory, with each session's text already split into words. It is saved as one
   `postcard` file, written to a temp file and renamed.
4. **`SessionService`** (`service.rs`) is what the app calls. It returns the plain types in `dto.rs`.
5. **The app** (`app/src/app.rs`) shows the cached sessions first, then re-scans in the background. It re-scans when the
   window regains focus too, at most every 30 seconds. The slow calls run off the UI thread.

A re-scan works on a copy of the index and swaps it in when done, so searches are never blocked by it.

## Rules the engine keeps

- **Agents' files are only read.** The index and settings live in Logbook's own data folder.
- **A missing agent loses nothing.** If none of an agent's folders exist, its cached sessions stay.
- **Kept copies.** A source whose agent deletes its files (Claude Code) also returns the transcript, and the index keeps it.
  When the file goes, the session is marked as deleted instead of dropped. If the file returns, it is read again.
- **Resume is a program and arguments**, never one shell string, and only for an id that passes `is_safe_id`.
- **The cache has no schema.** When the shape of `index::Entry` or the encoding changes, raise the version in `CACHE_FILE`
  (`paths.rs`) and add the old name to the clean-up list beside it.

## Search

`fts_query.rs` splits the query into lowercase words, and every word must match the start of a word in the session. A query in
double quotes matches the exact phrase. Names, transcripts and the paths of changed files are searched. A session id also
matches, whole or from its first 8 characters, and so does a pasted resume command.

## Adding an agent

1. Add a variant to `Agent` in `core/src/models.rs`.
2. Write a module in `core/src/source/` that implements `Source`, and add it to `all()` in `mod.rs`.
3. Add the agent's name and resume command to `app/src/model/agents.rs`.
4. Add a fixture history to the tests (`core/tests/`, `app/src/tests.rs`).

The reasons behind this shape are in [the plan](PLAN.md).
