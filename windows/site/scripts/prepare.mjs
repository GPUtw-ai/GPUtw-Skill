// Runs before VitePress: writes the changelog pages from GitHub Releases (docs/adr/0004),
// copies shared images, and checks that every locale has the same pages.

import { copyFileSync, existsSync, mkdirSync, readdirSync, statSync, writeFileSync } from 'node:fs'
import { join, relative } from 'node:path'
import { LOCALES, PAGES, REPO, REPO_ROOT, SITE_ROOT } from '../.vitepress/pages.mjs'

const INTRO = {
  en: {
    title: 'Changelog',
    lead: 'Every release of GPUtw MCP for Windows, newest first, from the release notes on GitHub.',
    published: 'Published',
    download: 'Release page',
  },
  'zh-TW': {
    title: '版本紀錄',
    lead: 'GPUtw MCP for Windows 的每個版本，由新到舊排列。內容取自 GitHub 上的發行說明，以英文撰寫。',
    published: '發布日期',
    download: '發行頁面',
  },
  ja: {
    title: '変更履歴',
    lead: 'GPUtw MCP for Windows の各リリースを新しい順に掲載します。内容は GitHub のリリースノートから取得しており、英語で書かれています。',
    published: '公開日',
    download: 'リリースページ',
  },
  ko: {
    title: '변경 기록',
    lead: 'GPUtw MCP for Windows의 모든 릴리스를 최신순으로 보여 줍니다. 내용은 GitHub 릴리스 노트에서 가져오며 영어로 작성되어 있습니다.',
    published: '게시일',
    download: '릴리스 페이지',
  },
}

async function fetchReleases() {
  const headers = { Accept: 'application/vnd.github+json', 'User-Agent': 'gputw-mcp-windows-docs' }
  const token = process.env.GITHUB_TOKEN || process.env.GH_TOKEN
  if (token) headers.Authorization = `Bearer ${token}`
  const releases = []
  for (let page = 1; ; page++) {
    const response = await fetch(`https://api.github.com/repos/${REPO}/releases?per_page=100&page=${page}`, { headers })
    if (!response.ok) {
      throw new Error(`GitHub Releases request failed: ${response.status} ${await response.text()}`)
    }
    const batch = await response.json()
    releases.push(...batch)
    if (batch.length < 100) break
  }
  return releases
    .filter((release) => !release.draft && !release.prerelease)
    .sort((a, b) => new Date(b.published_at) - new Date(a.published_at))
}

/** One heading level down, and without a first heading that only repeats the release name. */
function releaseBody(body, tag) {
  let lines = (body || '').replace(/\r\n/g, '\n').trim().split('\n')
  if (lines[0]?.startsWith('#') && lines[0].includes(tag)) lines = lines.slice(1)
  let fenced = false
  return lines
    .map((line) => {
      if (/^\s*(```|~~~)/.test(line)) fenced = !fenced
      return !fenced && /^#{1,5} /.test(line) ? `#${line.replace(/^#/, '##')}` : line
    })
    .join('\n')
    .trim()
}

function changelog(code, releases) {
  const t = INTRO[code]
  const parts = [`# ${t.title}`, '', t.lead, '']
  for (const release of releases) {
    const date = release.published_at.slice(0, 10)
    parts.push(
      `## ${release.tag_name}`,
      '',
      `${t.published}: ${date} · [${t.download}](${release.html_url})`,
      '',
      // Release notes are Markdown, not Vue templates.
      '::: v-pre',
      releaseBody(release.body, release.tag_name),
      ':::',
      '',
    )
  }
  return parts.join('\n')
}

function markdownFiles(directory, skip) {
  const found = []
  for (const name of readdirSync(directory)) {
    const path = join(directory, name)
    if (skip.has(path)) continue
    if (statSync(path).isDirectory()) found.push(...markdownFiles(path, skip))
    else if (name.endsWith('.md')) found.push(path)
  }
  return found
}

function checkParity() {
  const expected = ['index', ...PAGES.map((page) => page.slug)].sort()
  const skip = new Set(
    ['node_modules', '.vitepress', 'scripts', 'public', 'README.md', ...LOCALES.filter((l) => l.prefix).map((l) => l.prefix.slice(0, -1))]
      .map((name) => join(SITE_ROOT, name)),
  )
  const problems = []
  for (const locale of LOCALES) {
    const root = join(SITE_ROOT, locale.prefix)
    const found = markdownFiles(root, locale.prefix ? new Set() : skip)
      .map((path) => relative(root, path).replace(/\\/g, '/').replace(/\.md$/, ''))
      .sort()
    const missing = expected.filter((slug) => !found.includes(slug))
    const extra = found.filter((slug) => !expected.includes(slug))
    if (missing.length) problems.push(`${locale.code}: missing ${missing.join(', ')}`)
    if (extra.length) problems.push(`${locale.code}: not in .vitepress/pages.mjs: ${extra.join(', ')}`)
  }
  if (problems.length && process.env.DOCS_ALLOW_MISSING_PAGES === '1') {
    console.warn(`warning: locales do not have the same pages (allowed for local drafts):\n  ${problems.join('\n  ')}`)
    return
  }
  if (problems.length) {
    throw new Error(`Locales do not have the same pages:\n  ${problems.join('\n  ')}`)
  }
  console.log(`locales: ${LOCALES.map((l) => l.code).join(', ')} have the same ${expected.length} pages`)
}

const releases = await fetchReleases()
if (!releases.length) throw new Error('No published GitHub Release found for the changelog.')
for (const locale of LOCALES) {
  const file = join(SITE_ROOT, locale.prefix, 'changelog.md')
  mkdirSync(join(SITE_ROOT, locale.prefix), { recursive: true })
  writeFileSync(file, changelog(locale.code, releases))
}
console.log(`changelog: ${releases.length} releases, ${releases.map((r) => r.tag_name).join(', ')}`)

const banner = join(REPO_ROOT, 'assets', 'banner.png')
if (existsSync(banner)) copyFileSync(banner, join(SITE_ROOT, 'public', 'og-banner.png'))

checkParity()
