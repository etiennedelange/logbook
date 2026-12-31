# Changelog

All notable changes to Logbook. Add an entry under `[Unreleased]` in the same PR as the change;
`pnpm release` dates the section, and it becomes the top of the GitHub release notes. Newest first. The
format follows [Keep a Changelog](https://keepachangelog.com/en/1.1.0/).

## [Unreleased]

## [0.6.10] - 2026-12-30

### Added
- **Third-party notices.** About opens the licences of the open-source software and fonts Logbook is built with.

### Fixed
- **Tables when zoomed in.** Above 100% zoom, a table in a transcript broke short words over two lines even with room to spare. Columns now fit their words at any zoom.
- **Resuming in a folder with a `;` in its name.** Windows Terminal reads `;` as the start of another command, so the folder's name is now escaped.
- **About on deleting the index.** It said the index was safe to delete. Deleting it also deletes Logbook's copies of sessions their agent has removed, and About now says so.
- **About on going online.** It said nothing leaves your machine. Your sessions don't, but Logbook does ask GitHub for updates, and About now says both.

### Security
- **Dependency updates.** `serde_json`, `url`, `heapless` and `pin-project-lite` are updated past their published advisories.

## [0.6.9] - 2026-12-08

### Added
- **Copilot CLI sessions show their attached files.** The files a session keeps in its `files/` folder (notes, scripts, reports) now appear on the Files tab, and each opens as a diff of its contents.
- **Images open as pictures.** A screenshot or other image a Copilot CLI session keeps in its `files/` folder opens on the Files tab as the image itself, with its size, instead of an empty diff.

### Changed
- **One title bar across the window.** The top of the window is a single bar, as in other Windows apps: the Logbook icon and name at the start, and the update pill, About and full-height minimise, maximise and close buttons at the end. The sidebar, list and session start below it.

## [0.6.8] - 2026-11-16

### Changed
- **A quieter top bar.** The session title now heads the session itself instead of the title bar, and the
  branch pill, the list's title and the sidebar's icon are gone (the list still shows the repo and branch on
  each row). The selected agent in the sidebar is easier to spot.

## [0.6.7] - 2026-11-16

### Changed
- **A lighter title bar.** The sidebar header shows just the Logbook icon instead of the wordmark, and pane
  titles are medium weight rather than bold, so the top row feels less squished.

## [0.6.6] - 2026-11-14

### Changed
- **Logbook is now a native app.** It's rewritten in Rust and drawn with GPUI instead of a web view, so it
  uses less memory and doesn't need WebView2. It looks and works the same: the same screens, shortcuts,
  themes and zoom. Installed copies update to it in place, with the same **Update now**, and the window
  remembers its size and place between runs.

## [0.6.5] - 2026-11-13

### Changed
- **Window buttons look like Windows 11's.** Minimise, maximise and close are now full-height, flush with
  the top-right corner, with the close button turning red edge to edge. The title bars are also much shorter (32px, like Windows, instead of 60px): the line under a pane's title moved into
  the content below it.

## [0.6.4] - 2026-11-05

### Added
- **The files a session changed.** A Claude Code session that created or edited files gets a **Files**
  tab next to its transcript: each file with how many times it was edited and the lines added and
  removed, and the shell commands that may have changed other files. Click a file to see each edit as a
  diff. Search matches these paths too, so `indexer.rs` finds the sessions that changed it and opens them
  on that file. Copilot CLI sessions will follow once their edit records are checked.
- **Search by session id.** Paste a session's id, its first 8 characters, or a whole resume command
  (`claude --resume …`) into search to find that session.

## [0.6.3] - 2026-11-05

### Added
- **Your last message stays in sight.** Scroll down a long reply and the message you sent that it
  answers stays pinned as one line at the top of the transcript. Click it to read more of it, then
  **Jump to message** to go back to it.

## [0.6.2] - 2026-11-03

### Added
- **Stats.** **Stats** in the sidebar (`5`) shows your sessions, messages, active days and current streak
  for the last 7 days, 30 days or 26 weeks, with a day-by-day activity map, the hours you start sessions,
  your agents and top repositories, and a few highlights. Click a repository or an agent to see its
  sessions, or your chattiest session to open it. Sessions found while it's open arrive with a **+1**.

### Fixed
- **A restored Claude Code session can be resumed again.** A transcript put back exactly as it was (from the
  Recycle Bin, say) stayed marked "source deleted", so Logbook wouldn't resume it.

## [0.6.1] - 2026-11-03

### Added
- **See where your sessions come from.** **2 sources** at the bottom of the sidebar lists the folder Logbook
  reads for each agent, how many sessions came from it and when Logbook last read it, with a button to open
  it. A folder that doesn't exist yet (an agent you haven't installed) says **Not found**.

### Fixed
- **Check for updates says what it found.** In About, its answer ("Logbook is up to date", or why the
  check failed) was hidden behind the About window, so the button seemed to do nothing.

## [0.6.0] - 2026-11-02

### Fixed
- **Update now works behind a shared address.** It could fail with a 403 error, from GitHub's limit on
  downloads through its API per address (an office network or a VPN reaches it quickly). Updates now
  download from the release's ordinary link.
- **Re-index shows what it found.** After **Re-index** (`r`) on a small set of sessions, the list could
  stay as it was until the next change: a new session didn't appear and a deleted one wasn't marked.
- **The window no longer slides up.** Picking a session or opening a search match could scroll the whole
  app upwards, leaving a blank strip at the bottom and a stray scroll bar (#23).

## [0.4.0] - 2026-11-02

### Changed
- **A calmer look.** The sidebar, session list and transcript each get their own shade. The session pane's
  title bar is a single line with the branch. **Resume**, copy and open folder sit in a dock under the
  transcript that shows the command they run (`copilot` or `claude`) and where. Your messages are bubbles
  on the right. The sidebar shows repositories as folders and no longer shows the index count.

## [0.3.0] - 2026-11-02

### Added
- **Claude Code.** Logbook now reads Claude Code sessions (`~/.claude/projects`) alongside the Copilot
  CLI's, in one list and one search. With both, an **Agents** group in the sidebar filters to one
  (`Alt+1`, `Alt+2`), and each row says which agent it's from. **Resume** runs `claude --resume <id>` in
  the session's folder. Claude Code sessions are filed under the same repository as Copilot ones.
- **Kept copies.** Claude Code deletes transcripts after 30 days. Logbook keeps its own copy of each
  conversation, so a deleted session stays searchable and readable, marked "source deleted"; it can't be
  resumed.

### Fixed
- **The window's close button stays visible on hover.** It turned white on a clear background, so it
  vanished under the pointer in the light theme.
- **Session titles have more room.** The open-folder button moved next to the folder path, and in a narrow
  window **Resume** shrinks to its icon, so the title is cut short less often. The dates under it no
  longer get cut off either.

## [0.2.0] - 2026-11-02

### Added
- **Updates.** Logbook checks GitHub for new releases. When one is out, **Update** appears in the
  toolbar, and **What's New** shows its release notes. **Update now** installs it and restarts Logbook,
  which then shows what changed once. **About → Check for updates** checks right away. Coming from 0.1.1,
  download this installer once by hand; after that Logbook updates itself.

## [0.1.1] - 2026-11-02

### Fixed
- **The Windows installer builds.** 0.1.0 was tagged but its installer build failed, so it was never
  published; 0.1.1 is the first release, with everything listed under 0.1.0.

## [0.1.0] - 2026-11-02

The first release.

### Added
- **Keyword search** over session names and full transcripts, with highlighted snippets.
- **Time ranges**: all sessions, today, the last 7 days or the last 30 days (`1`–`4`).
- **Repositories**: filter to one repository from the sidebar.
- **Transcript view** with the session's metadata.
- **Resume** opens a terminal in the session's folder running `copilot --resume=<id>`, or **Copy**
  copies the command.
- **Incremental indexing** into a small cache in your local app data folder: only sessions that changed
  are scanned again. Logbook re-indexes when its window regains focus, or when you press `r`.
- **Keyboard**: `/` search, `↑`/`↓` move, `Enter` resume, `Esc` close, `?` about, `Ctrl`+wheel zoom.
