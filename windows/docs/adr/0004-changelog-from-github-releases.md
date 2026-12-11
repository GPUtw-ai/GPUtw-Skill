# The changelog comes from GitHub Releases

The site's changelog page is generated at build time from the notes of every GitHub Release of this repository, through the GitHub API. There is no `CHANGELOG.md` in the repository. Release notes already exist for every version and are written once per release, so a second copy would drift from them. The notes are in English, so the changelog body is English on all four locales (en, zh-TW, ja, ko); only the page's own heading and introduction are translated.

## Considered Options

- **A `CHANGELOG.md` per locale**: every release would be written four times, by hand.
- **One English `CHANGELOG.md` as the source for both the Release notes and the site**: workable, but it moves the source of truth away from where releases are already written, for no gain on the site.

## Consequences

Building the site needs network access to the GitHub API and a token (the workflow's `GITHUB_TOKEN`) to avoid rate limits. Editing a release's notes on GitHub changes the changelog at the next deploy.
