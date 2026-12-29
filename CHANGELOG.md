# Changelog

All notable changes to this project are documented in this file. The format is based on
[Keep a Changelog](https://keepachangelog.com/en/1.1.0/), and the project adheres to
[Semantic Versioning](https://semver.org/spec/v2.0.0.html).

German version: [CHANGELOG.de.md](CHANGELOG.de.md).

## [Unreleased]

### Changed

- The browser tab shows the pad's title (its first non-empty line) instead of just "NextPad", so several open pads
  can be told apart; it follows changes by everyone writing. The print view carries the same title, which the print
  dialog suggests as the PDF file name.

### Fixed

- The email before deletion names a pad by the plain text of its first line, without Markdown marks such as `**`.

## [1.1.1] - 2026-12-07

### Changed

- Markdown, rating, page break and template are back in the toolbar itself. The “Insert” menu is gone,
  the “Format” menu stays.
- Base font size of the start page and the other framed pages is 1rem instead of 1.0625rem (16 instead of
  17 px at the browser default). It follows the browser setting as before.
- Text in the editor and in the timeline is 1rem instead of 15px (16 px at the browser default) and now follows
  the browser setting.

### Security

- `serde_json` 1.0.157 instead of 1.0.154 (RUSTSEC-2026-0649, RUSTSEC-2026-0650).

## [1.1.0] - 2026-12-06

### Added

- Fireworks show the number of the new year in the middle, large and slowly pulsing.

### Fixed

- For screen readers: the buttons bold, italic, underline, strikethrough, the lists, the alignment and “author
  colors” now report whether they are switched on (`aria-pressed`).
- Leaving a toolbar menu with the Tab key no longer leaves it open.

## [1.0.0] - 2026-12-05

First stable version. The code is the same as 0.30.1.

### Changed

- The public interface is fixed and changes incompatibly only with 2.0: Etherpad API, LTI 1.3 endpoints and start
  parameters, addresses of pads, read-only ids and exports, environment variables `NEXTPAD_*`, format of the theme
  directory. Database migrations only go forward. The list is in the README.

## [0.30.1] - 2026-12-05

### Added

- Manual: chapter “Structure and extend the text” on tables, task list, rating, table of contents, Markdown, page
  break, format, sender and document type, and earlier versions. The pictures of the chapter “Create a pad” show the
  new toolbar.

### Fixed

- The lock next to the number of participants also appeared on pads without a password. It now appears only with a
  password.

## [0.30.0] - 2026-12-05

### Changed

- Pad toolbar: it shows 14 instead of 28 controls on the left. Font size, colour, alignment and indent are in the
  “Format” menu. Markdown, rating, page break and template are in the “Insert” menu. The “Table” menu appears only
  inside a table. Sender and document type of the PDF are under “Share and export”. The author colours button is
  on the right.

### Fixed

- Help: the note on the table of contents now names both conditions for leaving out the pad title.

## [0.29.1] - 2026-12-04

### Changed

- Table of contents without the pad title: if the first heading is the only level-1 heading and more headings
  follow, it is the title of the pad and no longer appears in the table of contents block, nor in the HTML,
  Markdown, text, Word and PDF exports (including `getHTML` and `getText` of the API). The sidebar keeps it for jumping. Pads with several level-1 headings
  are unchanged.

## [0.29.0] - 2026-12-03

### Added

- Word export as .docx from the pad's Markdown export. Styling comes from the theme
  (`word` in `theme.json`: body font, heading font, logo masthead with accent rule); without a
  theme the export stays neutral.

## [0.28.1] - 2026-11-30

### Changed

- With an institution footer from the theme, the footer line with help link and site name is gone (help stays in
  the header) and the footer is as wide as the content.

## [0.28.0] - 2026-11-30

### Added

- Institution footer from the theme: the text `rahmen.fuss_html` in `theme.json` puts columns with address, links and
  a closing line above the footer links of the start and help pages, in German and English. NextPad provides the
  styling. Without a theme nothing changes.

## [0.27.0] - 2026-11-30

### Security

- jsonwebtoken 12 with curve25519-dalek 5.1 (RUSTSEC-2026-0620). NextPad only accepts RS256 and never ran the
  affected code. Three exceptions in `server/.cargo/audit.toml` are gone.

### Changed

- After an update, an editor that is still open with the old bundle stops writing: the server closes its connection
  with code 4409, the editor shows “NextPad has been updated” with a reload button and keeps the text for copying.
  Before, such an editor could remove elements it did not know from a pad. Editors from versions before this check
  stay disconnected until they are reloaded. Programs that use `/ws` themselves send the bundle id from `/status`
  as `?v=`. Browser test `buendeltest`.

## [0.26.0] - 2026-11-29

### Added

- Seasonal decoration on the start and help pages, off by default: `NEXTPAD_SCHMUCK=kalender` shows snow from the
  first Sunday of Advent until 26 December and fireworks on 31 December and 1 January (Central European Time). CSS
  only, with an off switch, hidden with `prefers-reduced-motion` and in print, never in the editor. YunoHost
  package: setting “Seasonal decoration”.

## [0.25.0] - 2026-11-25

### Added

- “My course pads” on the start page: after signing in through Moodle or ILIAS, teachers see the course activities
  they moderate, grouped by course, with links to the activity in the learning platform. Course and activity names
  are stored at each launch, so pads show their names after the next launch.

### Changed

- Database schema version 3 (new table `pad_lti_namen`). NextPad backs up the database before the upgrade. Older
  versions do not start on the upgraded database, so a rollback needs the backup as well.

## [0.24.0] - 2026-11-24

### Added

- Toolbar list “Template” in the text pad inserts the group work or minutes outline at the cursor, in German and
  English. Undo removes it again. Browser test `vorlagetest`.

## [0.23.1] - 2026-11-23

### Security

- lettre updated to 0.11.24. Fixes RUSTSEC-2026-0560 to RUSTSEC-2026-0565: SMTP command injection through a bare LF
  or CR, mail for an address with a quoted local part going to another address, forged replies after STARTTLS and
  denial of service through malformed or oversized SMTP replies. NextPad uses lettre only for retention mails
  (`NEXTPAD_SMTP_URL`).
- url updated to 2.5.9. Fixes RUSTSEC-2026-0592, a stack overflow in `Url::origin()` on nested `blob:` URLs.

## [0.23.0] - 2026-11-23

Same as release candidate 0.23.0-rc.1 from 2026-11-16 apart from the version number.

### Upgrade

- The square layout formerly called `hsd` is now `eckig`: CSS class `theme-eckig`, file `static/eckig.css`. The
  old custom properties for the red accent and the blue, green and yellow house colours are now `--accent`,
  `--house-blue`, `--house-green` and `--house-yellow`. A stylesheet in the theme folder that uses the old names needs updating.
- `NEXTPAD_THEME=hsd` without `theme.json` in the theme folder still works: it starts as `eckig` with `hsd.css` from the
  theme folder and logs a warning.
- An installation with layout `eckig` and without its own accent shows dark grey instead of red after the upgrade.
  `farben.akzent` in `theme.json` or the accent under "Appearance" brings a colour back.
- Schema version 2: new columns `pads.stil` (sender) and `pads.art` (document type). The first start copies the
  database to `snapshots/vor-schema-1-2-<date>.sqlite`. Version 0.22 refuses to start on the migrated database.

### Added

- Themes of your own in `NEXTPAD_THEME_DIR` with a `theme.json` (format 1): name, base layout, stylesheet, logo,
  background, house font, colours and replaced texts. NextPad refuses to start on a newer format, a missing required
  key, an unknown base layout or a path leading out of the folder. An invented example theme lives in
  `server/tests/theme-beispiel/` and is part of the browser tests.
- The YunoHost package accepts any theme name instead of a fixed list.
- Typesetting templates in the theme folder (`satzvorlagen` in `theme.json`): Typst modules with
  `#let vorlage(meta, body)`. A theme template with the id `standard` replaces the built-in neutral one. NextPad sets
  each template once at start; a broken one drops out with its Typst error in the log and on
  `/admin/erscheinungsbild`, and PDFs fall back to `standard`. Further font directories via `schriften`.
- Sender and document type per pad. A theme with `gestaltungen` in `theme.json` lists
  senders (name, cut of the house font, body text group, logo or acronym with descriptor); `vorgabe` names the one
  that applies when nobody chooses. Every theme template that passed the start check is a document type. Whoever can
  edit a text pad chooses both in the toolbar (`POST /p/<id>/gestaltung`); the choice applies to all PDFs of the pad.
  Templates get the sender as `meta.absender`.
- The editor shows the typefaces of the PDF where the theme's stylesheet provides for it: classes
  `np-vorlage-<id>` and `np-mit-absender` on `<body>`, the cuts as `--np-schnitt`, `--np-schnitt-vorgabe` and
  `--np-fliesstext`. Cuts are served at `/theme/stile/<id>.ttf`. Other open editors switch without reloading.
- Table hooks: the PDF content calls `np-linie`, `np-kopf` and `np-quer`. A template may define them to draw its own
  table rules or to keep wide tables upright; otherwise the built-in grid and landscape pages apply.
- Wide tables in the PDF: a table with seven or more columns goes on its own landscape page together
  with a heading directly above it. Table rows no longer break across pages unless a cell is so long that the row
  might not fit on one page.
- Page breaks: Ctrl+Enter (Mac: ⌘+Enter) or a toolbar button inserts a page break block. It appears
  as a dashed line, becomes a weak page break in the PDF (no empty pages), `break-after: page` in HTML and the
  print view, an HTML comment in Markdown and an empty line in text. `setHTML` reads `break-before`/`break-after:
  page` and the old `page-break-*: always`. Version 0.22 does not know the block and removes it when a pad is
  opened; the rest of the text stays.

### Changed

- The built-in PDF layout is now the Typst module `server/src/satz/standard.typ`. Its output is unchanged.
- The layout `eckig` no longer defaults to red: its accent is dark grey (`#333`, dark mode `#c4c4c4`) on the start
  page, in the editor and in the quiz. A theme sets its own accent with `farben.akzent` in `theme.json`, an admin
  under "Appearance". The warning in the editor status bar uses the error red `#b00020`, the text colour "Red" is
  now `#d32f2f` (4.98:1 on white). Text that already has the old red keeps it.

## [0.22.1] - 2026-11-15

### Security

- Bundled SQLite updated through rusqlite 0.43 (libsqlite3-sys 0.40). Fixes RUSTSEC-2026-0459 (CVE-2026-119375):
  SQLite before 3.54.0 could return uninitialized memory when it opened a database together with a crafted `-wal`
  file. NextPad is exposed only where it opens files from someone else, for example `nextpad check` on a foreign
  backup.

## [0.22.0] - 2026-11-15

### Upgrade

- The first start on an existing database writes `snapshots/vor-schema-0-1-<date>.sqlite` next to it and sets
  schema version 1.

### Added

- `nextpad snapshot <target> [--quelle <database>]` writes a consistent copy of the running database and checks
  it. `nextpad check <file>` checks integrity and schema version: exit 0 fits, 3 newer than this program, 1 error.
- Schema version in the database. A program refuses to start on a newer database and copies an older one to
  `snapshots/` before migrating it.

### Changed

- Theme `hsd`: the base style shipped in the program no longer contains a house font or house colour. A file
  `hsd.css` in `NEXTPAD_THEME_DIR` is loaded after it and served at `/theme/hsd.css`. Without that file the
  theme uses the editor font (Quicksand) and a dark grey accent. Installations with theme `hsd` that
  want the previous look need `hsd.css` in their theme folder before upgrading.
- YunoHost package: a backup contains a snapshot of the database instead of the live file with its WAL; `secrets/`
  and `theme/` are backed up on their own. An upgrade takes a snapshot first, because YunoHost's pre-upgrade backup
  contains no pads. After a failed upgrade the restore puts that snapshot back when the database is newer than the
  program. The two newest snapshots of each kind are kept. Manual copies `data/nextpad.sqlite.vor-*` move to
  `archiv/` once.

### Fixed

- CI: clippy 1.100 flagged two index loops in the appearance warnings (`needless_range_loop`).

## [0.21.0] - 2026-11-14

### Upgrade

- Back up `data/` before updating and update while nobody is writing. Links, quotes and dividers are new
  elements in the document. A browser tab that still runs the previous editor does not know them.

### Added

- Links: a typed or pasted address becomes a link, Markdown `[text](address)` works when typing, pasting and in
  the Markdown dialog, and the chain button or Ctrl+K turns selected text into a link. Only `http:`, `https:` and
  `mailto:` are accepted; the server checks the address again on every export. While writing, a click on a link
  shows the full address with "Open", "Edit" and "Remove link"; in the read-only view the click opens it in a new
  tab. Links are part of HTML, Markdown, plain text ("text (address)") and PDF exports and of the HTML import.
- Quotes: `> ` at the start of a line or "Quote" in the paragraph style menu. Exported to Markdown, plain text
  and PDF, and read from `<blockquote>` on import.
- Dividers: `---` at the start of a line. `<hr>` is read on import.

### Changed

- Defaults no longer name a specific institution, in every theme including `hsd`: the institution falls back
  to "Hochschule" and the subtitle to "Writing together in the browser". Set both under "Appearance" to keep
  a previous wording.

### Fixed

- Pasted Markdown no longer loses content: heading levels 5 and 6 become level 4 instead of level 1, and an image
  (`![text](address)`) stays in the text as characters instead of aborting the whole paste. If reading the text
  as Markdown fails, it is inserted unchanged as paragraphs.
- Timeline: marked as busy (`aria-busy`) while the history loads, so screen readers and tests wait for it.
  Two browser tests read the slider too early on slow CI runners.
- CI: actions for Node 24 (v7). The server job builds and tests in Debian 12 (`rust:1-bookworm` container) on a
  runner pinned to `ubuntu-24.04`.

## [0.20.0] - 2026-11-04

### Added

- Code blocks: three backticks (optionally with a language, such as ```` ```python ````) or "Code" in the
  paragraph style menu. Pasted text stays as it is inside a code block. Tab and Shift+Tab indent by two
  spaces; Esc followed by Tab leaves the editor. Author colours stay visible. The language is kept in HTML
  (`class="language-…"`) and Markdown. No syntax highlighting.
- Import: `<pre>` in HTML (`setHTML`, restore from a Moodle backup) becomes a code block again instead of a
  paragraph with inline code.

### Changed

- PDF: the house design (house font, fonts and logo from `NEXTPAD_THEME_DIR`) applies only with
  `NEXTPAD_THEME=hsd`. With `nextpad` and `rund` the PDF shows only a logo uploaded under "Appearance" and the
  accent colour, set in Liberation Sans. Before, these themes also used the house font and the theme folder.

### Fixed

- Markdown export of code blocks no longer escapes `<`, `>` and `&`; the fence grows when the code contains
  backticks. The PDF of a code block no longer shows formatting tags and uses Liberation Mono (now built in).

## [0.19.0] - 2026-11-02

### Upgrade

- Back up `data/` before updating. The database gets two new columns (`pads.pw_hash`, `pads.owner_link_hash`)
  and two new tables (`pad_unlocks`, `pad_owners`); they are added automatically on the first start.

### Changed

- Sign-in errors, help and retention notes speak of "the learning platform" or "Moodle or ILIAS" instead of
  Moodle only. The account line reads "Signed in through the learning platform".
- Guests see "Guest" in English instead of the stored placeholder "Gast", also in the timeline.
- Container files: English comments, fewer of them; OCI labels instead of `maintainer`.
- Manual: wide tables that scroll sideways on phones can be reached with the keyboard.
- Idea collection: participants see "Ideensammlung · Mitmachen" ("Idea collection · Take part") above the
  collection. Only the person who moderates still sees "Bearbeitungsansicht" ("Editing view").
- LTI: the QR code and "Back to course" lead back to the platform the launch came from. NextPad reads the
  platform from the `tool_platform` claim and builds the links for Moodle and ILIAS; for other platforms it shows
  neither. Before, both always used Moodle addresses.
- Idea collection and quiz: the hints for course participants no longer name Moodle.
- Manual: the films have a sound track with clicks, a buzzer and soft music. They still start muted.
- Project site ordered by audience: teaching situations, features and learning platforms first, then a part
  "For operation" with data protection, technology and accessibility, including the limits of the drawing board
  and the buzzer.
- Manual: clearer order on "Create a pad" and "Create a quiz"; a way out for moderation bound to one browser.

### Added

- Owner link for free pads: under "My pad", whoever manages a pad can create a link that lets another
  browser manage it as well, for example on the lecture hall PC or after clearing browser data. It is shown once,
  stored only as a hash, and a new link or revoking it removes browsers that joined through the old one.
- Password for free pads: whoever created a pad can set, change or remove a password under "Participants" in
  "Protection". Without access, the page asks for the password; export, timeline, live connection and the read-only
  link are closed as well. Only an Argon2id hash is stored; changing the password ends all previous access.
  Failed attempts are limited per network (30 in 15 minutes, reset by a correct password, so typos behind a
  lecture hall NAT do not lock the room); a pad itself is never locked, only slowed down after 20 failures.
  Attempts are counted before checking so parallel requests cannot get past the limit. Trivial passwords and the
  pad name are rejected. A lock next to the number of people shows a protected pad; owners see a one-time hint
  where to set a password.
  If the password cannot be read, the pad stays closed. Changing an existing password asks first; anyone with the pad
  open sees a notice with "Reload" instead of losing unsaved text. The content is not encrypted (end-to-end
  encryption follows separately).
- Manual chapter "Which tool when": teaching situations by group size, time and room, assignments to adopt,
  notes on data protection and accessibility, in German and English.
- The help page links to the manual on the project site (nextpad.github.io/handbuch, /en/manual) with step-by-step
  guides and short films. The quiz section links to its three guides.
- Manual chapter on the idea collection with two guides and films (create, collect and moderate), in German and
  English. The help section of the idea collection links to them.
- Manual chapter "Embed in Moodle" with real screenshots from Moodle 5.3: adding an activity to a course for
  teachers and registering the LTI 1.3 tools for the Moodle administration, in German and English.
- Manual page "Create a pad" under Getting started with real screenshots: creating a pad, writing together,
  entering one's name, sharing the link and exporting, in German and English.
- Manual chapter "Embed in ILIAS" with real screenshots from ILIAS 11: adding an object to a course for teachers
  and registering the LTI 1.3 tools for the ILIAS administration, in German and English.

### Fixed

- Manual: the link from the idea collection to the Moodle chapter no longer ends on a missing page.

## [0.18.0] - 2026-10-30

### Added

- Three looks for schools and universities: `nextpad` (square, petrol), `rund` (rounded, Lexend) and the
  existing `colibris` (slightly rounded). `hsd` stays. Fonts ship with the program as Latin WOFF2 subsets; nothing is
  loaded from the network. The subset of Liberation Sans is called "NextPad Sans" because the font licence reserves
  the original name.
- Cargo feature `pdf` (on by default) for PDF typesetting with Typst. The container image builds without it and
  stays small; pads there offer no PDF export, `/export/pdf` answers 404 with a note in both languages, and the email
  before deletion attaches the plain PDF. CI checks both builds and starts the image.
- `docker-compose.yml` and `.env.example` following linuxserver.io.
- Project site at https://nextpad.github.io (Zola), with the three looks.
- `web/test/browsertests.sh themes`: axe checks of the start page and the idea collection for every look, light and
  dark.

### Changed

- The repository moved to https://github.com/NextPad/NextPad; releases from 0.17.3 on are published there.
- **The default look is now `nextpad` instead of `colibris`.** Set `NEXTPAD_THEME=colibris` to keep the old look.
  YunoHost installations keep their stored choice.
- An unknown `NEXTPAD_THEME` stops the start with an error.
- Only the `hsd` look names the university in the subtitle; the others say "Writing together in the browser".

### Fixed

- `colibris` start page has a heading and a main landmark for screen readers.
- `colibris` start page meets WCAG 2.2 AA: dark panel behind the form, white button text, 44 px targets, 16 px input
  text (contrast was 1.87:1 and 3.05:1 before).

## [0.17.3] - 2026-10-29

### Changed

- The HTTP API reads `multipart/form-data` with the multipart support of axum (multer) instead of a hand-written
  parser. Quoted boundaries, blank lines inside values and broken bodies are covered by unit tests; a broken part
  ends reading and keeps the fields read so far.
- `CONTRIBUTING` and `SECURITY` exist in English and German (`*.de.md`).

## [0.17.2] - 2026-10-29

### Fixed

- Placeholders in texts are filled in one pass, so braces in a pad title or a name are never replaced.
- The language switch stores the choice for the email before deletion only when the click comes from NextPad itself;
  a link on another site can no longer change it. The cookie for the page language is set as before.
- The last German-only answers of the API (origin check, restoring without a version, owner-only actions) follow the
  language of the request.

## [0.17.1] - 2026-10-29

### Fixed

- In a free pad with an institution logo, the logo at the top left of the toolbar now leads to the start page, like
  the house icon; it is named for screen readers and is at least 44 px large.
- Restoring an earlier version from the timeline keeps the indentation of paragraphs and headings (contributed in #1).
- The error pages of the Moodle sign-in (LTI) follow the language: the person’s own choice, otherwise the language
  from Moodle, otherwise the browser language. Before they were German only.
- The “Author colours on/off” button in the editor toolbar was German on English pages.

## [0.17.0] - 2026-10-29

Upgrade note: the database gains the column `authors.sprache`, added automatically on start. Back up the database
before updating; an older version keeps working with the extra column.

### Added

- German and English throughout: pages and messages, help, editor, idea collection (including the board for the
  projector), quiz grid, buzzer measurement, exports, the email before deletion and the appearance settings page for
  admins. Text in pads and everything people enter stays as written.
- Language choice, in this order: the person’s own choice through the “DE | EN” switch in the page header and the
  editor toolbar (remembered for a year, also inside the Moodle activity; it returns to the same page), the language
  from Moodle at LTI launch (`launch_presentation.locale`), the browser language, otherwise German.
- Exports follow the language of the request: table of contents in HTML, text, Markdown and PDF; PDF header, date
  and page numbers (with English hyphenation); print view. The idea collection’s CSV is comma-separated in English
  (`No,Entry,Votes,Done`, `ideas.csv`) and stays semicolon-separated in German. A quiz question table may start with
  the English header row `Category | Points | Question | Answer`.
- The email before deletion uses the language the owner last chose while signed in through Moodle, with the PDF in
  that language; without a choice it contains both languages, German first.
- Inviting from the editor: “Share and export” (formerly “Export”) starts with “Copy link” and, where the device
  offers it, “Share via device”. If copying is blocked, for example inside Moodle, the link appears selected for
  copying by hand. Only for free pads; menu entries are at least 44 px high.
- Operating documentation in English and German: `server/README.md` (configuration), `docs/docker.md` and the
  YunoHost documents are English, with German versions next to them (`*.de.md`, YunoHost `doc/*_de.md`). The YunoHost
  configuration panel and install questions have English labels throughout.

### Changed

- CI runs the browser and API tests (`web/test/browsertests.sh`) against freshly started servers, with the same
  script as locally, including the appearance settings test that before only ran by hand; clippy runs with
  `-D warnings`. Four tests that only printed values (sync, timeline, guests, Markdown) now check them and fail with
  exit code 1, as do all others.
- Buzzer and buzzer measurement: each clock sync request gives up after 3 s, so a hanging connection no longer keeps a
  phone on an old offset. The measurement page and its verdict now say what is measured (how much the clock sync
  varies, not whether the clock is right) and that the reaction time includes the short query until the button
  appears; a failed receipt report is retried once and then shown instead of being dropped. Measurement and game
  share one 50 ms threshold.
- A lock poisoned by a crash under the lock is still recovered, but now logged as an error with its location.
- `web/package.json` carries the server version; a unit test keeps both in step. `CITATION.cff` names the current
  version again.

### Fixed

- The help mentioned a “Share” button that did not exist.
- The email before deleting an idea collection named a button that is actually called “Teilen, zeigen, sichern”.
- On English pages in the look `hsd`, the start page showed the German default subtitle.
- The read-only label in the editor was German on English pages, and the logo in the editor toolbar was announced as
  a fixed institution name regardless of the configured institution.

## [0.16.0] - 2026-10-29

### Added

- Restore an earlier version from the timeline: the owner of a free pad (in Moodle: teachers) can bring back any step or
  saved version with “Diesen Stand wiederherstellen”. The server rebuilds that version and applies it as a new change,
  so the version before stays in the timeline. Other people and read-only links cannot restore (server-side check).
- Add-ons can be switched per instance with `NEXTPAD_ADDONS` (comma-separated `ideen`, `quiz`, `zeichenbrett`; unset =
  all, empty = none). A switched-off add-on has no start page tile, routes, help section or Moodle activity type;
  existing pads show a notice and keep their data, which is still removed when the pad is deleted. The YunoHost package
  asks at install time and offers the switches in its configuration panel; existing installations keep all add-ons.

### Changed

- The pad is the core; idea collection, quiz grid (with buzzer and buzzer measurement) and drawing board are add-ons in
  `server/src/addons/`. Each describes itself (tables, routes, page, export, tile, help, Moodle type), and the core no
  longer checks pad types one by one. The live channel and QR codes are shared core services.
- The deletion notice for a quiz no longer attaches an empty PDF; it says how to save the quiz instead.

## [0.15.0] - 2026-10-28

### Added

- Quiz countdown: the time per question is set when creating the quiz (default 10 seconds, 0 turns it off). It runs in
  large type on the projector from the moment a question opens; afterwards the buzzer takes no more presses.
- The projector shows the reaction time of the first team (time from opening the question to the press).
- After a wrong answer (minus points) the question stays open and the projector shows “Jetzt dran” with the next team
  in the buzz order; the order marks the wrong answer.
- End screen statistics: fastest team and mean reaction time per team.

### Fixed

- A failed SQLite write batch (for example a locked database) is retried with growing pauses instead of being dropped.
  Loading a pad and the history export now wait for pending writes and report an error if they cannot be stored.
- Scoring is only accepted for the question that is currently open in a running game.

## [0.14.0] - 2026-10-28

### Added

- Quiz game flow: after saving, the board is locked and phones pick their team (switching allowed). “Spiel starten”
  unlocks the board and fixes the teams. “Spiel beenden” shows the result at any time, also with open fields.
  “Neues Spiel” resets points and played fields and keeps questions and teams. “Rückgängig” after ending resumes the
  game. Quizzes running before the update keep running.
- Buzzer on the projector: the team that pressed first appears in large type (“gleichauf” when two teams are within
  50 ms), and a buzzer sound plays at the first press of a question. The sound is generated in the browser, can be
  switched off in the menu, and plays only after the lead has clicked once on the page (browser rule).
- Lead tools moved into a “⋯” menu on the right (undo, QR code, full screen, edit questions, buzzer measurement, sound),
  so the top stays free for the game.

## [0.13.1] - 2026-10-28

### Changed

- Quiz on the phone: with a team chosen and no question open, a line says that the buzzer appears as soon as the lead
  opens a question. Before, the phone showed nothing and the buzzer seemed broken.
- The team choice is hidden on the end screen.
- No team change during a running game: once a question is open or played, “Team wechseln” is gone, and the server
  refuses a press from a device that already pressed for another team in this game. Joining late still works.

## [0.13.0] - 2026-10-28

### Added

- Moodle activities show “Zurück zum Kurs” (back to the course): text pads in the toolbar, quiz and idea collection in
  the header. The link leads to the Moodle course page (`…/course/view.php?id=<context id>`), remembered at each launch,
  and opens in the top window when the activity is embedded.
- Quiz: while the lead has the buzzer measurement open, everyone else sees “An der Messung teilnehmen” in the top
  right corner of the quiz. This is the way into the measurement from Moodle, where the QR code leads to the quiz.
  The button disappears about 15 seconds after the lead leaves the measurement page and is hidden during a question.

- Task lists by typing Markdown: “- [ ] ” and “- [x] ” now turn into a task (before, the dash made a bullet point and
  “[ ]” stayed as text). “[ ] ” at the start of a line and pasted Markdown already worked.

### Fixed

- Quiz buzzer stuck at “Verbinde …” after the page was reloaded with a team already chosen (back from the buzzer
  measurement, launched again from Moodle, or reloaded by the phone after the screen lock). The clock sync only started
  when a team was picked; it now also starts when the page loads with a stored team.
- PDF export shows thumbs up and down for ratings, drawn like in the editor, instead of “+2 · −1”.
- Indent and outdent buttons always return the focus to the text, also when nothing changes. Before, a following Tab
  moved the focus to the next button.

## [0.12.3] - 2026-10-28

### Added

- Indenting plain paragraphs and headings, not only list items: Tab and Shift+Tab or the indent and outdent buttons
  move the paragraph (or all selected paragraphs) by one step, up to eight steps. Lists keep nesting with Tab, tables
  keep moving between cells. HTML, plain text and PDF exports keep the indentation; Markdown has none.

### Known limitations

- Importing HTML (API `setHTML`, templates) does not read indentation back.

## [0.12.2] - 2026-10-28

### Fixed

- Moodle activities: the QR code on the quiz board, the buzzer measurement and the idea wall was empty. It now leads to
  the activity in Moodle (`…/mod/lti/view.php?l=<id>`), remembered at each launch from Moodle; scanning means signing in
  to Moodle and landing in the activity. Without a known address the QR button is hidden.

## [0.12.1] - 2026-10-28

### Added

- Buzzer and buzzer measurement: if the browser cannot keep the screen on (no Screen Wake Lock or request refused),
  the phone shows how to turn off auto-lock for the session.

## [0.12.0] - 2026-10-28

### Added

- Quiz board buzzer: viewers pick their team on their phone and get a large buzzer while a question is open and not
  revealed. Phones sync their clock with the server every few seconds; the server ranks teams by the time of the press,
  not by arrival, fixes the order half a second after the first press and marks teams less than 50 ms apart as tied.
  One press per phone and question; implausible times fall back to arrival and are marked. The order is shown on the
  projector and on the phones, and the first team is marked next to the scoring buttons.
- Plain text pad as a Moodle course activity: custom parameter `typ=pad` (or tool URL `…/lti/pad`) opens a pad of
  its own for each activity, like an Etherpad group pad; only people who start it from Moodle get in.

## [0.11.1] - 2026-10-28

### Changed

- Quiz board: tiles stand out from the background (white with a black frame and edge) and react to mouse and keyboard
  focus: they invert, lift slightly and get a red edge. No movement with reduced motion.

## [0.11.0] - 2026-10-28

### Added

- Buzzer measurement for the quiz board: phones join via QR code, sync their clock with the server every few seconds
  and press on a signal from the lead. The lead sees round-trip times, remaining clock error, signal delay and how often
  the first press by arrival differs from the first press by corrected time, plus a verdict and a CSV export. Stores
  only times and the device type (iOS, Android, other), no names.

### Changed

- Quiz board: played fields are locked (the server refuses to reopen them; undo brings a question back), the changed
  score is highlighted briefly (static outline with reduced motion), and during a question only reveal, scoring and
  full screen are shown.
- Quiz board: after the last question an end screen shows the ranking, the winner (or a tie) and, for discussion, the
  questions nobody solved or that were solved only after a wrong answer.

## [0.10.0] - 2026-10-28

### Added

- Quiz board: a new pad kind for a review quiz in class. The lead pastes a table (category, points,
  question, answer), names the teams and runs the board on the projector; everyone else follows live
  on their phone via QR code. Answers reach viewers only after they are revealed. Points per team,
  undo, keyboard control (Space, Esc, Z) and a score export. Available from the start page and via LTI.

## [0.9.3] - 2026-10-28

0.9.2 was built but not released; its fixes are part of this release.

### Added

- "Open or create" without a name creates a pad with a random name, like "New pad".

### Fixed

- Emoji in the PDF (such as the thumbs of ratings) were empty boxes; the PDF now embeds the monochrome
  Noto Emoji font (SIL Open Font License 1.1) as fallback.
- The tighter spacing from 0.9.1 now actually ships: it was only in the generated stylesheet, which the
  release build overwrites, and is now in the source stylesheet of the editor bundle.
- The cache-busting version of the editor stylesheets now also covers the stylesheet of theme `hsd`, so browsers
  load a changed theme instead of keeping the old one for up to a year.

## [0.9.1] - 2026-10-28

### Changed

- Theme `hsd`: all editor headings in Arial bold like the LaTeX templates of the house; the house font stays on the start page
  wordmark and level-1 headings in the PDF. Line height 1.4 instead of 1.55.
- Tighter spacing in both themes: list items without paragraph gap (2 px between items), headings with more
  space above than below; also in the timeline and print view.

## [0.9.0] - 2026-10-27

### Added

- Tables: toolbar button inserts a 3 × 3 table with header row; the "Tabelle" menu (active inside a table)
  adds or deletes rows and columns and toggles the header row. Markdown tables (`| A | B |` with a `| --- |`
  line) become tables on paste and in the Markdown dialog. Exported as HTML table, GFM table, text and
  Typst table in the PDF; `setHTML` reads tables back, so Moodle backup and restore keeps them.
- Rating with thumbs up and thumbs down as an inline block. One vote per person and rating, click again to
  withdraw. Votes live in the Y.Map `ratings` under `<rating id>:<author>`, so simultaneous votes do not
  overwrite each other; copied ratings get a new id. Exports show the counts (`👍 3 · 👎 1`, PDF `+3 · −1`);
  HTML export and `setHTML` carry the votes along. The browser counts the votes, not the server.
- Table of contents: sidebar in the left margin (toggle "H" on the right of the toolbar, remembered per
  browser; above the text on narrow screens) and as a block in the text via "Ins Pad einfügen". Both
  update live; the block exports as linked list (HTML, headings get `id="abschnitt-N"`), list (Markdown,
  text) and Typst outline with page numbers (PDF).

### Changed

- Task list button uses the icon font like the other buttons instead of the ☑ character.

## [0.8.2] - 2026-10-26

### Fixed

- Projector view of an idea collection shows the QR code also in a fresh browser: the join link now depends on
  the link that was opened, not on an existing cookie.
- Start page without a background image: template tiles stay inside the entry panel on wide screens.

## [0.8.1] - 2026-10-26

### Changed

- Logo without red: the speech bubble and its tail are both house blue (favicon, header, README).

## [0.8.0] - 2026-10-26

### Added

- Appearance settings for admins at `/admin/erscheinungsbild` (theme `hsd`): name and subtitle in the header,
  institution name, logo (PNG, JPEG, WebP or script-free SVG), start page background with credit, accent and
  three house colours. Lines and tints for light and dark mode are derived with WCAG contrast checks or set by
  hand; the page warns about weak contrasts. Applies to start page, help, editor, idea collection, projector view
  and PDF export. Reset to the server defaults at any time.
- Admins are Moodle administrators signing in via LTI, or addresses listed in `NEXTPAD_ADMINS`
  (YunoHost: configuration panel).

### Changed

- The NextPad mark appears in the header only when no institution logo is set; without a logo, mark and name
  link to the start page.
- Editor (theme `hsd`) takes the accent from a variable instead of a fixed red.

## [0.7.0] - 2026-10-26

### Added

- Logo: a filled speech bubble in house blue with a red tail (blue since 0.8.1), a line of text and a cursor inside.
  It serves as favicon (SVG, 32 px PNG, Apple touch icon), stands before the name in the page header
  and on the projector view; README files show it as a word mark (`docs/bilder/`).

## [0.6.1] - 2026-10-26

### Changed

- Editor (theme `hsd`) follows the softened design: active tool and participant count as house-blue
  tint with an underline instead of black, controls with 4 px radius, timeline buttons outlined.
- Start page: panels over the photo 94 % opaque instead of 88 %. Measured on the rendered page
  (`web/test/transparenz.mjs`, text against the least favourable background pixel), every text now
  reaches at least 7.4:1 in light and 7.6:1 in dark mode (before: 6.4:1).
- Idea collection: the read-only link is gone (the projector view covers it); "Link zum Mitmachen
  kopieren" is a button with a short explanation like "Leinwand öffnen"; the header reads
  "Ideensammlung · Bearbeitungsansicht".

### Fixed

- The editor's writing area has an accessible name ("Text des Pads"); screen readers announced
  only "text field" before.

## [0.6.0] - 2026-10-26

### Added

- Idea collection: projector view (`/p/<id>/leinwand`) with the most popular open posts in large
  type, live, and a QR code for joining (free collections only).

### Changed

- Design softened within the corporate design, always derived from the house colours:
  blue, green and yellow as tints (12 %, yellow 30 %) for surfaces and darkened to 70 % for lines
  (at least 3:1, WCAG 1.4.11); in dark mode the house colours themselves. Black only for the main
  action. Controls get a 4 px radius, surfaces stay square. Start page tiles carry a tinted icon.
- Idea collection: sorting as tabs; a cast vote shows house blue; new posts flash in yellow
  (a static marker with reduced motion); done posts show a green check and the word "erledigt";
  moderation as icon buttons; the question is edited via a pencil next to the heading.

## [0.5.0] - 2026-10-26

### Added

- Idea collection as a Moodle activity: an "External tool" (LTI 1.3) with the custom parameter
  `typ=ideen` (or tool URL `…/lti/ideen`) opens a collection of its own for each activity.
  Only people who start it from Moodle get in (group session as with Etherpad group pads,
  works embedded too); teachers moderate, the activity name becomes the question
  (`web/test/ltitest.mjs`).

### Changed

- Idea collection: empty-state text fits the situation (course, everything done).

## [0.4.0] - 2026-10-26

### Added

- Idea collection (start page tile "Ideensammlung", modelled on liveask): everyone posts ideas
  or questions without a name and votes; one vote per person and post, checked by the server.
  Whoever created the collection sets the question, marks posts as done or hides them.
  Changes reach all open pages live (Server-Sent Events). Read-only link for the projector,
  export as Markdown, text or CSV (`web/test/ideentest.mjs`, `web/test/ideen-a11y.mjs`).

### Changed

- Start page: the tile "Leeres Pad" is gone (opening a new name already creates a pad); the
  text template "Ideensammlung" is replaced by the idea collection, old links lead there.
  Desktop shows three tiles per row.

## [0.3.3] - 2026-10-26

### Changed

- Start page (theme `hsd`, desktop): the entry panel is as wide as the panel below it.

## [0.3.2] - 2026-10-26

### Changed

- Start page (theme `hsd`, desktop): the photo now reaches down to the footer; sign-in, recently
  opened pads and the note sit on their own translucent panel, aligned with the entry panel.

### Fixed

- A hidden "recently opened" list no longer leaves an empty gap above the sign-in.

## [0.3.1] - 2026-10-26

### Changed

- Only the name `nextpad` remains: settings must use the prefix `NEXTPAD_*`, the database
  file is `nextpad.sqlite`, cookies are `nextpad_*`.

### Fixed

- Opening a pad no longer clears the list of recently opened pads (introduced in 0.3.0).

## [0.3.0] - 2026-10-26

### Changed

- Technical name is now `nextpad` throughout: program and crate, settings `NEXTPAD_*`,
  database file `nextpad.sqlite`, cookies `nextpad_login`, `nextpad_author`, `nextpad_lti`,
  status name, browser object `window.nextpad`.

### Added

- Help page: section "Über NextPad" with author and link to the source code.
- READMEs: section on why Rust, including attack surface.
- CI runs `cargo audit`; advisories that cannot be reached from NextPad are documented in
  `server/.cargo/audit.toml`.
- `#![forbid(unsafe_code)]` for the server.

## [0.2.12] - 2026-10-26

### Added

- CI workflow for GitHub (`.github/workflows/ci.yml`): build, tests and clippy of the server.

### Changed

- Example addresses in the documentation and the configuration panel use the documentation
  range `192.0.2.0/24`; the LTI example platform is called `test-moodle`.
- `web/test/markdowntest.mjs` creates its own group and pad and no longer needs a fixture file.
- The operator name (`NEXTPAD_SITE_NAME`) is empty by default; without it the footer shows
  only "NextPad". Previously the operator was hard-coded in the plain start and info pages.
- Binaries for the YunoHost app come from the GitHub releases.

### Fixed

- Container image label states the licence correctly as EUPL-1.2 (was Apache-2.0).

## [0.2.11] - 2026-10-25

### Added

- Dark mode in the pad: toggle in the toolbar (◐), the choice is kept in the browser; without
  a choice the pad follows the device setting. Works for both themes; text on author colours
  stays dark (`web/test/darktest.mjs`, axe colour contrast clean).

## [0.2.10] - 2026-10-25

### Changed

- "Leeres Pad oder Vorlage" is open by default.
- Signing out is easier to find: a proper button on the start page ("Über Moodle angemeldet
  als …"), a sign-out button in the pad under "Teilnehmende", and `GET /logout` shows a short
  page with a sign-out button instead of 405 (`web/test/logouttest.mjs`).

## [0.2.9] - 2026-10-25

### Changed

- "Neues Pad" moved into the entry panel as a collapsible section ("Leeres Pad oder Vorlage",
  native `details`/`summary`, works without JavaScript); closed by default, so the start page
  shows the main task first. Compact tiles inside, two columns from 480 px.

## [0.2.8] - 2026-10-25

### Changed

- Larger photo: 200 px on phones, 300 px on tablets; on wide screens the entry panel sits fully
  on the photo, which grows with the panel. Entry panel slightly translucent over the photo
  (88 %). Less black: only the main action stays black, "Leeres Pad" and the Moodle sign-in
  get thin grey borders.

## [0.2.7] - 2026-10-25

### Changed

- Start page for phones first: slim photo band (112 to 200 px) with the entry panel overlapping
  it, so the main action sits in the first screen even at 320 × 640. One button "Öffnen oder
  anlegen" with a sentence on what happens, the access note ("Kein Passwortschutz …") right
  under the field. Title in Arial Bold, sentence case. Sign-in via Moodle as a secondary button
  above the templates. "Neues Pad" as a list with icon, name, short description and chevron on
  phones, five cards on wide screens. Field and button stacked on phones, smaller header logo.
  Type sizes in rem so they follow the browser's font size.

## [0.2.6] - 2026-10-25

### Changed

- Start page reduced: a photo band with a single opaque panel (title, pad name, open) as the
  one main task; below on a calm surface a row of five tiles to create a pad (names only),
  the recent list without frame, sign-in via Moodle as one sentence and a short note above
  the footer instead of the "Gut zu wissen" box. Body text 17 px, hints about half as long,
  header aligned with the content column.

## [0.2.5] - 2026-10-25

### Changed

- Split start page from 0.2.4 withdrawn: header, photo behind the panels and footer are back
  as in 0.2.3. With a background photo the panels are now slightly translucent (88 % opacity);
  secondary text keeps at least 6.3:1 contrast in the worst case.

## [0.2.4] - 2026-10-25

### Changed

- Start page on wide screens (1000 px and up) with a background photo: split layout like the
  Moodle login page (Boost theme, e.g. ZBIW). The photo fills the left side on its own, the
  controls sit on a calm surface on the right, header and footer belong to the right column.
  Narrower screens keep the previous layout.

## [0.2.3] - 2026-10-25

### Added

- Task lists you can tick off: Markdown `- [ ]` / `- [x]` while typing and when pasting,
  toolbar button, sync of the checked state; exported to HTML (checkboxes), Markdown, text
  and PDF; kept through `getHTML` → `setHTML` (Moodle course backup and restore)
  (`web/test/tasklist.mjs`).

### Changed

- Incoming remote changes are applied at most once per frame, with a longer interval when
  applying gets expensive (up to 250 ms). With 100 people typing into the same paragraph,
  remote input now appears after about 170 ms instead of several seconds
  (`web/src/yjs-batch.js`, also used by the whiteboard).

## [0.2.2] - 2026-10-25

### Added

- Load test with 100 people on one pad (400 inputs/s): median around 50 ms, p99 under
  80 ms; footer aligned (`web/test/belastung.mjs`, `belastung-leicht.mjs`,
  `browser-unter-last.mjs`).

## [0.2.1] - 2026-10-25

### Added

- Feedback on tap, side safe areas, hint box, arrows in "recently opened"; package source
  Gitea.

## [0.2.0] - 2026-10-24

### Added

- Renamed to NextPad, address `/np`; write thread for SQLite and update-log compaction;
  Typst cache bounded.
- Whiteboard prototype via Excalidraw; profile pictures from Moodle; PDF typesetting with
  Typst; free pads with ownership and retention; LTI 1.3 sign-in; switchable appearance.

### Changed

- Pilot switched to a YunoHost app (`packaging/nextpad_ynh`).
