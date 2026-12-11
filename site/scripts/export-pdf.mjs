// After `vitepress build`: prints every page to PDF with Chromium, then joins each locale's
// pages behind a cover with a table of contents into the full-documentation PDF.

import { createServer } from 'node:http'
import { existsSync, mkdirSync, readFileSync, statSync, writeFileSync } from 'node:fs'
import { dirname, extname, join, normalize } from 'node:path'
import { chromium } from 'playwright'
import { PDFDocument } from 'pdf-lib'
import {
  BASE,
  LOCALES,
  SECTIONS,
  SITE_ROOT,
  SITE_URL,
  docsVersion,
  fullDownload,
  pageDownload,
} from '../.vitepress/pages.mjs'

const DIST = join(SITE_ROOT, '.vitepress', 'dist')
// A page of text and a few screenshots stays well under this. Raster effects in print
// (blur, noise, glass) once made every page about 12 MB.
const MAX_PAGE_PDF_BYTES = 3 * 1024 * 1024
const VERSION = docsVersion()

const TYPES = {
  '.html': 'text/html; charset=utf-8',
  '.js': 'text/javascript',
  '.css': 'text/css',
  '.json': 'application/json',
  '.png': 'image/png',
  '.svg': 'image/svg+xml',
  '.woff2': 'font/woff2',
  '.woff': 'font/woff',
}

function serve() {
  const server = createServer((request, response) => {
    let path = decodeURIComponent(new URL(request.url, 'http://x').pathname)
    if (!path.startsWith(BASE)) return response.writeHead(404).end()
    path = normalize(join(DIST, path.slice(BASE.length)))
    if (!path.startsWith(DIST)) return response.writeHead(403).end()
    const candidates = [path, `${path}.html`, join(path, 'index.html')]
    const file = candidates.find((candidate) => existsSync(candidate) && statSync(candidate).isFile())
    if (!file) return response.writeHead(404).end()
    response.writeHead(200, { 'Content-Type': TYPES[extname(file)] || 'application/octet-stream' })
    response.end(readFileSync(file))
  })
  return new Promise((resolve) => server.listen(0, '127.0.0.1', () => resolve(server)))
}

const COVER = {
  en: { kicker: 'Documentation', contents: 'Contents', page: 'p.' },
  'zh-TW': { kicker: '使用文件', contents: '目錄', page: '頁' },
  ja: { kicker: 'ドキュメント', contents: '目次', page: 'p.' },
  ko: { kicker: '문서', contents: '목차', page: 'p.' },
}

const escape = (text) => text.replace(/[&<>"]/g, (c) => ({ '&': '&amp;', '<': '&lt;', '>': '&gt;', '"': '&quot;' })[c])

/** The cover reuses the site's own fonts and backdrop by replacing the body of a site page. */
function coverHtml(locale, startPages) {
  const t = COVER[locale.code]
  const rows = SECTIONS.map((section) => {
    const items = section.pages
      .map((page) => {
        const number = startPages.get(page.slug)
        return `<li><span>${escape(page.title[locale.code])}</span><i></i><b>${number}</b></li>`
      })
      .join('')
    return `<section><h3>${escape(section.title[locale.code])}</h3><ol>${items}</ol></section>`
  }).join('')
  return `
<style>
  @page { size: A4; margin: 0; }
  html, body { margin: 0; background: #0d1117; -webkit-print-color-adjust: exact; print-color-adjust: exact; }
  .cover { box-sizing: border-box; width: 210mm; height: 297mm; padding: 22mm 20mm; position: relative; overflow: hidden;
    color: #e0fcff; font-family: var(--font-console);
    background:
      radial-gradient(ellipse at 80% 0%, rgba(0,255,255,.16), transparent 55%),
      radial-gradient(ellipse at 0% 100%, rgba(191,0,255,.14), transparent 50%),
      linear-gradient(rgba(64,224,208,.07) 1px, transparent 1px) 0 0 / 12mm 12mm,
      linear-gradient(90deg, rgba(64,224,208,.07) 1px, transparent 1px) 0 0 / 12mm 12mm,
      #0d1117; }
  .frame { position: absolute; inset: 10mm; border: 1px solid rgba(64,224,208,.3);
    clip-path: polygon(8mm 0, 100% 0, 100% calc(100% - 8mm), calc(100% - 8mm) 100%, 0 100%, 0 8mm); }
  .corner { position: absolute; width: 14mm; height: 14mm; }
  .corner.a { right: 10mm; top: 10mm; border-top: 2px solid #00ffff; border-right: 2px solid #00ffff; }
  .corner.b { left: 10mm; bottom: 10mm; border-bottom: 2px solid #bf00ff; border-left: 2px solid #bf00ff; }
  .head { display: flex; align-items: center; gap: 8mm; margin-top: 18mm; }
  .head img { width: 30mm; height: 30mm; filter: drop-shadow(0 0 6mm rgba(0,255,255,.45)); }
  .kicker { font-family: var(--font-display); font-size: 10pt; letter-spacing: .3em; text-transform: uppercase; color: #40e0d0; margin: 0 0 3mm; }
  h1 { font-family: 'Orbitron', sans-serif; font-weight: 900; font-size: 30pt; line-height: 1.1; margin: 0; letter-spacing: .04em;
    background: linear-gradient(100deg, #00ffff, #40e0d0 45%, #bf00ff); -webkit-background-clip: text; background-clip: text; color: transparent; }
  .sub { font-family: 'Orbitron', sans-serif; font-weight: 700; font-size: 14pt; letter-spacing: .12em; color: #e0fcff; margin: 2mm 0 0; }
  .meta { margin: 14mm 0 0; display: flex; gap: 6mm; font-size: 9.5pt; }
  .meta span { padding: 2mm 4mm; border: 1px solid rgba(0,255,255,.45); background: rgba(0,255,255,.06); }
  .meta .version { font-family: 'Orbitron', sans-serif; font-weight: 700; color: #00ffff; letter-spacing: .08em; }
  .toc { margin-top: 18mm; padding: 8mm 9mm; background: rgba(13,17,23,.75); border: 1px solid rgba(64,224,208,.28);
    clip-path: polygon(5mm 0, 100% 0, 100% calc(100% - 5mm), calc(100% - 5mm) 100%, 0 100%, 0 5mm); }
  .toc h2 { font-family: var(--font-display); font-size: 11pt; letter-spacing: .25em; text-transform: uppercase; color: #40e0d0; margin: 0 0 5mm; }
  .toc section { margin-bottom: 4mm; }
  .toc h3 { font-family: var(--font-display); font-size: 9pt; letter-spacing: .18em; text-transform: uppercase; color: #00ffff; margin: 0 0 2mm; }
  .toc ol { list-style: none; margin: 0; padding: 0; }
  .toc li { display: flex; align-items: baseline; gap: 3mm; font-size: 10.5pt; line-height: 1.9; }
  .toc li i { flex: 1; border-bottom: 1px dotted rgba(64,224,208,.4); }
  .toc li b { font-family: 'Orbitron', sans-serif; font-weight: 500; font-size: 9pt; color: #00ffff; }
</style>
<div class="cover">
  <div class="frame"></div><div class="corner a"></div><div class="corner b"></div>
  <div class="head">
    <img src="${BASE}screenshots/app-icon.png" alt="">
    <div>
      <p class="kicker">${escape(t.kicker)}</p>
      <h1>GPUtw MCP</h1>
      <p class="sub">for Windows</p>
    </div>
  </div>
  <div class="meta"><span class="version">${escape(VERSION)}</span><span>${escape(SITE_URL + locale.prefix)}</span></div>
  <div class="toc"><h2>${escape(t.contents)}</h2>${rows}</div>
</div>`
}

async function settle(page) {
  await page.evaluate(async () => {
    await document.fonts.ready
    await Promise.all(
      [...document.images].map((image) =>
        image.complete ? null : new Promise((resolve) => { image.onload = image.onerror = resolve }),
      ),
    )
  })
}

const server = await serve()
const origin = `http://127.0.0.1:${server.address().port}`
const browser = await chromium.launch()
let files = 0
try {
  const page = await browser.newPage({ viewport: { width: 1100, height: 1400 } })
  await page.emulateMedia({ media: 'print' })
  for (const locale of LOCALES) {
    const pdfs = []
    for (const section of SECTIONS) {
      for (const entry of section.pages) {
        await page.goto(`${origin}${BASE}${locale.prefix}${entry.slug}`, { waitUntil: 'networkidle' })
        await settle(page)
        const bytes = await page.pdf({ format: 'A4', printBackground: true, preferCSSPageSize: true })
        if (bytes.length > MAX_PAGE_PDF_BYTES) {
          throw new Error(
            `${locale.code}/${entry.slug}: the PDF is ${(bytes.length / 1048576).toFixed(1)} MB. ` +
              'Check the print styles for blur, filters or other effects that print as images.',
          )
        }
        const target = join(DIST, pageDownload(locale.code, VERSION, entry.slug, 'pdf'))
        mkdirSync(dirname(target), { recursive: true })
        writeFileSync(target, bytes)
        files++
        pdfs.push({ slug: entry.slug, bytes })
      }
    }

    const full = await PDFDocument.create()
    full.setTitle(`GPUtw MCP for Windows ${VERSION} (${locale.code})`)
    const loaded = await Promise.all(pdfs.map((pdf) => PDFDocument.load(pdf.bytes)))
    const startPages = new Map()
    let next = 2
    loaded.forEach((document, index) => {
      startPages.set(pdfs[index].slug, next)
      next += document.getPageCount()
    })

    await page.goto(`${origin}${BASE}${locale.prefix}`, { waitUntil: 'networkidle' })
    await page.evaluate((html) => { document.body.innerHTML = html }, coverHtml(locale, startPages))
    await settle(page)
    const cover = await PDFDocument.load(
      await page.pdf({ format: 'A4', printBackground: true, preferCSSPageSize: true, pageRanges: '1' }),
    )
    for (const source of [cover, ...loaded]) {
      for (const copied of await full.copyPages(source, source.getPageIndices())) full.addPage(copied)
    }
    writeFileSync(join(DIST, fullDownload(locale.code, VERSION, 'pdf')), await full.save())
    files++
    console.log(`pdf: ${locale.code} ${full.getPageCount()} pages`)
  }
} finally {
  await browser.close()
  server.close()
}
console.log(`pdf: wrote ${files} files for ${VERSION}`)
