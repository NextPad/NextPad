# NextPad agent notes

[`CONTRIBUTING.md`](CONTRIBUTING.md) owns the build, the test runner, commit style, bilingual texts and the pull request rules. Read it before you build, test, commit or open a pull request.

## Pull requests

- Open a pull request only when the user asks for one. The base is `main` of https://github.com/NextPad/NextPad; check `git remote -v`, because `origin` may be a separate copy.
- Fill in [`.github/pull_request_template.md`](.github/pull_request_template.md) and follow [CONTRIBUTING.md#pull-requests](CONTRIBUTING.md#pull-requests).
- Capture the "before" state first, while the code is still unchanged: build `main`, take the screenshots, then start the change. A missing "before" is hard to recreate later.
- Take screenshots and videos with Playwright against a locally started server, as in [`web/test/shot-start.mjs`](web/test/shot-start.mjs) (phone viewport, light and dark). For motion and timing, record a video with the `recordVideo` context option.
- Keep captures outside the repository and upload them into the pull request description. If you cannot upload, hand the file paths to the user and say which image goes where.
