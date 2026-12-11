// After `vitepress build`: writes a portable Markdown file for every page and one for the
// whole documentation, per locale, into the built site's downloads/ folder.
// Portable means plain CommonMark/GFM: no frontmatter, no Vue, no VitePress containers or
// heading ids, and absolute URLs for links and images so the file works anywhere.

import { mkdirSync, readFileSync, writeFileSync } from 'node:fs'
import { dirname, join, posix } from 'node:path'
import {
  LOCALES,
  PAGES,
  SECTIONS,
  SITE_ROOT,
  SITE_URL,
  docsVersion,
  fullDownload,
  pageDownload,
  sourceFile,
} from '../.vitepress/pages.mjs'

const DIST = join(SITE_ROOT, '.vitepress', 'dist')
const VERSION = docsVersion()

const TITLE = {
  en: 'GPUtw MCP for Windows documentation',
  'zh-TW': 'GPUtw MCP for Windows 文件',
  ja: 'GPUtw MCP for Windows ドキュメント',
  ko: 'GPUtw MCP for Windows 문서',
}
const SOURCE = { en: 'Source', 'zh-TW': '來源', ja: 'ソース', ko: '출처' }
const CONTENTS = { en: 'Contents', 'zh-TW': '目錄', ja: '目次', ko: '목차' }
const CONTAINER_TITLES = {
  tip: { en: 'Tip', 'zh-TW': '提示', ja: 'ヒント', ko: '팁' },
  info: { en: 'Info', 'zh-TW': '資訊', ja: '情報', ko: '정보' },
  warning: { en: 'Warning', 'zh-TW': '注意', ja: '注意', ko: '주의' },
  danger: { en: 'Danger', 'zh-TW': '危險', ja: '危険', ko: '위험' },
}

/** Resolves a link or image path written in the page `slug` of `locale` to an absolute URL. */
function absolute(target, locale, slug) {
  if (/^[a-z]+:/i.test(target) || target.startsWith('#')) return target
  if (target.startsWith('/')) return SITE_URL + target.slice(1)
  const [path, hash] = target.split('#')
  const resolved = posix.normalize(posix.join(posix.dirname(`${locale.prefix}${slug}`), path))
  return SITE_URL + resolved + (hash ? `#${hash}` : '')
}

/** Turns one VitePress page into portable Markdown. */
export function portable(source, locale, slug) {
  let text = source.replace(/\r\n/g, '\n').replace(/^---\n[\s\S]*?\n---\n/, '')
  const out = []
  let fence = null
  let container = null
  for (const line of text.split('\n')) {
    const fenceMatch = line.match(/^\s*(```+|~~~+)/)
    if (fenceMatch) {
      if (!fence) fence = fenceMatch[1]
      else if (line.trim().startsWith(fence)) fence = null
      out.push(container ? `> ${line}` : line)
      continue
    }
    if (fence) {
      out.push(container ? `> ${line}` : line)
      continue
    }
    const open = line.match(/^:::\s*([\w-]+)\s*(.*)$/)
    if (open && !container) {
      container = open[1]
      if (container !== 'v-pre') {
        const title = open[2] || CONTAINER_TITLES[container]?.[locale.code] || ''
        if (title) out.push(`> **${title}**`, '>')
      }
      continue
    }
    if (line.trim() === ':::' && container) {
      container = null
      continue
    }
    let converted = line
      .replace(/\s*\{#[\w-]+\}\s*$/, '')
      .replace(/^<\/?figure[^>]*>$/, '')
      .replace(/^<figcaption>(.*)<\/figcaption>$/, '*$1*')
      .replace(/^\s*<img src="([^"]+)" alt="([^"]*)">$/, (_, src, alt) => `![${alt}](${src})`)
      .replace(/^\s*<span>(.*)<\/span>$/, '$1')
      .replace(/^<[A-Z][\w]*\s*\/>$/, '')
    converted = converted.replace(/(!?)\[([^\]]*)\]\(([^)\s]+)\)/g, (_, bang, label, target) =>
      `${bang}[${label}](${absolute(target, locale, slug)})`,
    )
    out.push(container && container !== 'v-pre' ? (converted ? `> ${converted}` : '>') : converted)
  }
  return out.join('\n').replace(/\n{3,}/g, '\n\n').trim() + '\n'
}

/** Shifts every heading down one level, outside code fences. */
function demote(markdown) {
  let fence = false
  return markdown
    .split('\n')
    .map((line) => {
      if (/^\s*(```|~~~)/.test(line)) fence = !fence
      return !fence && /^#{1,5} /.test(line) ? `#${line}` : line
    })
    .join('\n')
}

let files = 0
for (const locale of LOCALES) {
  const parts = []
  for (const page of PAGES) {
    const source = readFileSync(sourceFile(locale, page.slug), 'utf8')
    const body = portable(source, locale, page.slug)
    const url = `${SITE_URL}${locale.prefix}${page.slug}`
    const single = `${body}\n---\n\n${SOURCE[locale.code]}: <${url}> · ${VERSION}\n`
    const target = join(DIST, pageDownload(locale.code, VERSION, page.slug, 'md'))
    mkdirSync(dirname(target), { recursive: true })
    writeFileSync(target, single)
    files++
    parts.push(demote(body))
  }
  const contents = SECTIONS.map((section) =>
    [`- ${section.title[locale.code]}`, ...section.pages.map((page) => `  - ${page.title[locale.code]}`)].join('\n'),
  ).join('\n')
  const full = [
    `# ${TITLE[locale.code]}`,
    '',
    `${VERSION} · <${SITE_URL}${locale.prefix}>`,
    '',
    `**${CONTENTS[locale.code]}**`,
    '',
    contents,
    '',
    parts.join('\n---\n\n'),
  ].join('\n')
  writeFileSync(join(DIST, fullDownload(locale.code, VERSION, 'md')), full)
  files++
}
console.log(`markdown: wrote ${files} files for ${VERSION}`)
