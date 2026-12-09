# Contributing

Deutsche Fassung: [CONTRIBUTING.de.md](CONTRIBUTING.de.md)

Contributions are welcome: bug reports, suggestions and pull requests. This document
describes how development works.

## Development environment

```bash
git clone https://github.com/NextPad/NextPad.git
cd NextPad
bash web/build.sh          # editor and whiteboard bundles, needed before the first Rust build
cd server
cargo build
```

The editor in `web/` is built with pnpm (see `web/README.md`); the result
(`editor.js`, `editor.css`) is embedded into the server from `server/static/`.
`web/build.sh` copies the sources to `~/.cache/nextpad-web` and builds there, so the
project folder may sit on a `noexec` mount. After changing anything in `web/src/`, run
`web/build.sh` again and commit the rebuilt files in `server/static/` with your change.

## Tests and checks

```bash
bash web/build.sh
cd server
cargo test                         # unit tests
cargo clippy --all-targets -- -D warnings
cargo build                        # program for the browser tests
cd ..
bash web/test/browsertests.sh      # browser and API tests against freshly started servers
cd server && cargo build --release # release binary with LTO, stripped
```

`web/test/browsertests.sh` starts four servers with an empty data folder (main server,
LTI with a simulated platform, add-on server, appearance settings), then one more server per
theme for the axe check of start page and idea collection, and runs the tests in
`web/test/` with Playwright (Chromium): API, sync, timeline, restoring, editor, guests,
start page, languages, idea collection, quiz, buzzer, whiteboard, LTI, add-ons. The first
argument is the path to the program (default `server/target/debug/nextpad`); further
arguments select single tests. Once beforehand: `pnpm exec playwright install chromium` in
the build folder of `web/build.sh`. Every test exits with code 1 when a check fails. Load and
pilot tests and the remaining accessibility tests (`belastung*`, `ltipilot`, `remotetest`,
`a11y-*` except `a11y-start`) are run by hand.

The CI (`.github/workflows/ci.yml`) runs on every push to `main` and every pull request. It
builds the server and runs `cargo test`, clippy with `-D warnings` (also without the `pdf`
feature), `cargo audit` and the same test script. If a browser test fails, server
logs and test output are attached to the run as the artifact `browsertests`.

## Conventions

- Commit messages in English, imperative, no full stop at the end ("Keep indentation when
  restoring"). Below it, short points: what and why.
- No secrets, credentials or pad contents in the repository. What is ignored is listed in
  `.gitignore`.
- Everything people read in NextPad exists in German and English: texts belong in
  `server/src/texte/de.rs` and `en.rs` (or the catalogues of an add-on), never directly
  in the code. A unit test checks that both languages have the same keys and placeholders.
- Documents for people outside the project come in both languages: `X.md` in English,
  `X.de.md` in German, linked to each other and kept in step.
- New functionality comes with evidence (a test or a measurement) and an entry in
  `CHANGELOG.md`.

## Pull requests

This GitHub repository is published from a separate main repository. A pull request is
therefore not merged here; its commit is applied to the main repository with you as the
author and arrives here with the next release, which closes the pull request.

Fill in the template ([`.github/pull_request_template.md`](.github/pull_request_template.md)).
Every pull request, drafts included, follows these rules:

- **One problem per pull request.** Include every change the fix or feature needs (server,
  `web/`, rebuilt `server/static/`, tests, both languages, docs). Cleanup, refactors and a
  second fix go into their own pull requests.
- **Problem and change in plain words.** A short title. One or two sentences on the problem,
  for a bug with the steps to reproduce it, then how the change solves it. Link the issue if
  there is one.
- **Show that it works.** Name the tests and manual checks you ran and what you saw, and
  what you could not check. "Tests pass" alone is not evidence.
- **Before and after for every visible change.** Screenshots of the affected views before
  and after the change, in the variants the change touches (phone width, dark mode, German
  and English, projector board). Add a short video when motion, timing, sound or a sequence
  of steps matters (buzzer, quiz countdown, sync between two browsers).
- **Upload evidence to the pull request.** Drag screenshots and videos into the description
  on GitHub. Do not commit them to the repository.
- **Name your tools.** If an AI agent did the work, end the description with the model and
  the harness.

## Security reports

See [`SECURITY.md`](SECURITY.md).
