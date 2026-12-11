# Contributing

Thanks for helping with GPUtw MCP for Windows. It was built by CXPh03n1x (FHSH) and is part of the official GPUtw Skill repository since 2026-12-11; upstream development continues at [CXPhoenix/gputw-mcp-windows](https://github.com/CXPhoenix/gputw-mcp-windows).

Everyone taking part follows the [Code of Conduct](CODE_OF_CONDUCT.md). To report a vulnerability, follow [SECURITY.md](SECURITY.md) instead of opening an issue.

## Reporting a bug

Open a [bug report](https://github.com/CXPhoenix/gputw-mcp-windows/issues/new?template=bug_report.yml) and include:

- the launcher version and the packaged `upstream.json`
- your Windows version and MCP client (for example Codex or Claude Code)
- the steps that reproduce the problem, what you expected and what happened

Remove API keys and account-specific data from any logs or screenshots you share.

## Suggesting a change

Open a [feature request](https://github.com/CXPhoenix/gputw-mcp-windows/issues/new?template=feature_request.yml) before you start on a larger change, so we can agree on the approach first. Small fixes can go straight to a pull request.

## Development setup

You need Windows x64, the Rust MSVC toolchain, the Windows SDK, PowerShell 7 and Windows `tar.exe`. The first build downloads the pinned upstream assets.

```powershell
.\package-windows.ps1
cargo test --locked --manifest-path tray/Cargo.toml
python -m unittest discover -s tests -v
```

Before you push, run the same checks as CI:

```powershell
cargo fmt --manifest-path tray/Cargo.toml --all -- --check
cargo clippy --locked --manifest-path tray/Cargo.toml --all-targets -- -D warnings
```

For changes to stdio or the notification icon, also run the [desktop integration test](https://cxphoenix.github.io/gputw-mcp-windows/reference/build-and-test#desktop-integration-test) in an interactive Windows session.

### Documentation

The documentation site lives in `site/` and is written in four languages: English, Traditional Chinese, Japanese and Korean. A page added or changed in one language needs the same change in the other three; the build fails when the locales have different pages.

```powershell
cd site
npm ci
npx playwright install chromium
npm run dev
```

## Pull requests

- Branch from `main` and keep each pull request to one change.
- Fill in the pull request template, including how you verified the change.
- Update the documentation and the READMEs when behaviour changes.
- If the change touches the bundled GPUtw release, check the pins in `upstream.json` and the license notices.

Design decisions are recorded in [`docs/adr/`](docs/adr) and the project's terms in [GLOSSARY.md](GLOSSARY.md). Release notes are written on GitHub Releases; there is no `CHANGELOG.md` (see [ADR 0004](docs/adr/0004-changelog-from-github-releases.md)).

## License

By contributing, you agree that your contributions are licensed under the [MIT License](LICENSE).
