// The one list of pages, locales and download names. Used by the VitePress config,
// the locale parity check and the Markdown and PDF exports.

import { execFileSync } from 'node:child_process'
import { readFileSync } from 'node:fs'
import { fileURLToPath } from 'node:url'
import { dirname, join } from 'node:path'

export const SITE_ROOT = dirname(dirname(fileURLToPath(import.meta.url)))
export const REPO_ROOT = dirname(SITE_ROOT)
export const REPO = 'CXPhoenix/gputw-mcp-windows'
export const REPO_URL = `https://github.com/${REPO}`
export const BASE = process.env.DOCS_BASE || '/gputw-mcp-windows/'
export const SITE_URL = (process.env.DOCS_SITE_URL || 'https://cxphoenix.github.io') + BASE
export const ZIP_NAME = 'GPUtw-MCP-windows-x64.zip'

export * from './shared.mjs'
import { SECTIONS } from './shared.mjs'

export const PAGES = SECTIONS.flatMap((section) => section.pages)

/** The release this site documents: DOCS_VERSION, else the latest tag, else Cargo.toml. */
export function docsVersion() {
  if (process.env.DOCS_VERSION) return process.env.DOCS_VERSION
  try {
    return execFileSync('git', ['describe', '--tags', '--abbrev=0'], {
      cwd: REPO_ROOT,
      encoding: 'utf8',
      stdio: ['ignore', 'pipe', 'ignore'],
    }).trim()
  } catch {
    const cargo = readFileSync(join(REPO_ROOT, 'tray', 'Cargo.toml'), 'utf8')
    return 'v' + cargo.match(/^version\s*=\s*"([^"]+)"/m)[1]
  }
}

export function sourceFile(locale, slug) {
  return join(SITE_ROOT, locale.prefix, `${slug}.md`)
}

export function pageUrl(locale, slug) {
  return `${SITE_URL}${locale.prefix}${slug}`
}
