# The documentation site deploys on release, not on every push to main

The VitePress site under `site/` is built from a release tag and deployed to GitHub Pages only when a GitHub Release is published (or by manual dispatch). It does not track `main`. The site promises to describe the version people can download: its navbar shows the release tag and links to that release's ZIP, and the per-page and full-document PDF and Markdown files carry the version in their names. `main` can hold merged but unreleased features, so a site built from it would document behaviour the downloadable ZIP does not have. Pull requests still build the site (link check, locale parity, PDF generation) without deploying, so a broken site is caught before release.

## Considered Options

- **Deploy on every push to `main`**: the obvious default, dropped because of the mismatch above.
- **Versioned docs (one site per release)**: more than the project needs. The site shows only the latest release and keeps the history as a changelog page instead (see ADR 0004).

## Consequences

A documentation-only fix reaches the site only with the next release, or by running the deploy workflow by hand against the latest tag.

Tags made before the site existed (v0.4.0 and older) have no `site/` folder, so the first deployment must be run by hand with `ref: main`; the navbar still shows the latest release tag.
