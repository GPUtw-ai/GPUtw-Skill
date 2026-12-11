import { defineConfig, type DefaultTheme, type LocaleConfig } from 'vitepress'
import {
  BASE,
  LOCALES,
  REPO_URL,
  SECTIONS,
  SITE_URL,
  ZIP_NAME,
  docsVersion,
  fullDownload,
} from './pages.mjs'

const VERSION = docsVersion()

type Code = 'en' | 'zh-TW' | 'ja' | 'ko'

const UI: Record<Code, Record<string, string>> = {
  en: {
    description: 'Run the official GPUtw MCP server on Windows: API keys, the GPUtw Skill and platform status from one notification-area icon.',
    downloads: 'Download',
    fullPdf: 'Full documentation (PDF)',
    fullMd: 'Full documentation (Markdown)',
    zip: `App ${VERSION} (ZIP)`,
    releaseNotes: 'Release notes',
    outline: 'On this page',
    prev: 'Previous',
    next: 'Next',
    menu: 'Menu',
    top: 'Back to top',
    lang: 'Language',
    notFound: 'This page does not exist.',
    home: 'Home',
    edit: 'Edit this page on GitHub',
  },
  'zh-TW': {
    description: '在 Windows 上執行官方 GPUtw MCP 伺服器：用一個通知區域圖示管理 API 金鑰、GPUtw Skill 與平台狀態。',
    downloads: '下載',
    fullPdf: '完整文件（PDF）',
    fullMd: '完整文件（Markdown）',
    zip: `App ${VERSION}（ZIP）`,
    releaseNotes: '發行說明',
    outline: '本頁內容',
    prev: '上一頁',
    next: '下一頁',
    menu: '選單',
    top: '回到頂端',
    lang: '語言',
    notFound: '找不到這個頁面。',
    home: '首頁',
    edit: '在 GitHub 上編輯此頁',
  },
  ja: {
    description: 'GPUtw 公式 MCP サーバーを Windows で使うためのランチャー。API キー、GPUtw Skill、プラットフォームの状態を通知領域のアイコンひとつで扱えます。',
    downloads: 'ダウンロード',
    fullPdf: 'ドキュメント全体（PDF）',
    fullMd: 'ドキュメント全体（Markdown）',
    zip: `アプリ ${VERSION}（ZIP）`,
    releaseNotes: 'リリースノート',
    outline: 'このページの内容',
    prev: '前へ',
    next: '次へ',
    menu: 'メニュー',
    top: 'トップへ戻る',
    lang: '言語',
    notFound: 'このページは存在しません。',
    home: 'ホーム',
    edit: 'GitHub でこのページを編集',
  },
  ko: {
    description: 'Windows에서 GPUtw 공식 MCP 서버를 실행합니다. 알림 영역 아이콘 하나로 API 키, GPUtw Skill, 플랫폼 상태를 다룹니다.',
    downloads: '다운로드',
    fullPdf: '전체 문서 (PDF)',
    fullMd: '전체 문서 (Markdown)',
    zip: `앱 ${VERSION} (ZIP)`,
    releaseNotes: '릴리스 노트',
    outline: '이 페이지의 내용',
    prev: '이전',
    next: '다음',
    menu: '메뉴',
    top: '맨 위로',
    lang: '언어',
    notFound: '이 페이지가 없습니다.',
    home: '홈',
    edit: 'GitHub에서 이 페이지 편집',
  },
}

function sidebar(code: Code, prefix: string): DefaultTheme.SidebarItem[] {
  return SECTIONS.map((section) => ({
    text: section.title[code],
    items: section.pages.map((page) => ({ text: page.title[code], link: `/${prefix}${page.slug}` })),
  }))
}

function themeFor(code: Code, prefix: string): DefaultTheme.Config {
  const t = UI[code]
  return {
    nav: [
      { text: SECTIONS[0].title[code], link: `/${prefix}guide/getting-started`, activeMatch: `^/${prefix}guide/` },
      { text: SECTIONS[1].title[code], link: `/${prefix}reference/cli`, activeMatch: `^/${prefix}reference/` },
      {
        text: t.downloads,
        items: [
          // A .pdf link bypasses the router and gets no base, so add it here. A .md link
          // would be rewritten as a page link, so it needs the full URL.
          { text: t.fullPdf, link: `${BASE}${fullDownload(code, VERSION, 'pdf')}`, target: '_blank' },
          { text: t.fullMd, link: `${SITE_URL}${fullDownload(code, VERSION, 'md')}`, target: '_blank' },
          { text: t.zip, link: `${REPO_URL}/releases/download/${VERSION}/${ZIP_NAME}` },
        ],
      },
      {
        text: VERSION,
        items: [
          { text: t.releaseNotes, link: `${REPO_URL}/releases/tag/${VERSION}` },
          { text: SECTIONS[2].pages[0].title[code], link: `/${prefix}changelog` },
        ],
      },
    ],
    sidebar: sidebar(code, prefix),
    outline: { level: [2, 3], label: t.outline },
    docFooter: { prev: t.prev, next: t.next },
    sidebarMenuLabel: t.menu,
    returnToTopLabel: t.top,
    langMenuLabel: t.lang,
    notFound: { title: '404', quote: t.notFound, linkText: t.home },
    editLink: { pattern: `${REPO_URL}/edit/main/site/:path`, text: t.edit },
  }
}

const locales: LocaleConfig<DefaultTheme.Config> = {}
for (const locale of LOCALES) {
  const code = locale.code as Code
  locales[locale.key] = {
    label: locale.label,
    lang: locale.lang,
    link: `/${locale.prefix}`,
    description: UI[code].description,
    themeConfig: themeFor(code, locale.prefix),
  }
}

export default defineConfig({
  title: 'GPUtw MCP for Windows',
  base: BASE,
  cleanUrls: true,
  appearance: 'force-dark',
  srcExclude: ['scripts/**', 'README.md'],
  locales,
  head: [
    ['link', { rel: 'icon', href: `${BASE}screenshots/app-icon.png` }],
    ['meta', { name: 'theme-color', content: '#0D1117' }],
    ['meta', { property: 'og:image', content: `${SITE_URL}og-banner.png` }],
  ],
  vite: {
    define: { __DOCS_VERSION__: JSON.stringify(VERSION) },
  },
  markdown: {
    config(md) {
      // Put the download bar right under each page's first heading.
      md.core.ruler.push('doc_downloads', (state) => {
        const index = state.tokens.findIndex((token) => token.type === 'heading_close' && token.tag === 'h1')
        if (index === -1) return
        const token = new state.Token('html_block', '', 0)
        token.content = '<DocDownloads />\n'
        state.tokens.splice(index + 1, 0, token)
      })
    },
  },
  themeConfig: {
    logo: { src: '/screenshots/app-icon.png', alt: '' },
    siteTitle: 'GPUtw MCP',
    socialLinks: [{ icon: 'github', link: REPO_URL }],
    search: {
      provider: 'local',
      options: {
        locales: {
          'zh-TW': {
            translations: {
              button: { buttonText: '搜尋', buttonAriaLabel: '搜尋' },
              modal: {
                noResultsText: '找不到結果',
                resetButtonTitle: '清除',
                footer: { selectText: '選擇', navigateText: '移動', closeText: '關閉' },
              },
            },
          },
          ja: {
            translations: {
              button: { buttonText: '検索', buttonAriaLabel: '検索' },
              modal: {
                noResultsText: '結果がありません',
                resetButtonTitle: 'クリア',
                footer: { selectText: '選択', navigateText: '移動', closeText: '閉じる' },
              },
            },
          },
          ko: {
            translations: {
              button: { buttonText: '검색', buttonAriaLabel: '검색' },
              modal: {
                noResultsText: '결과가 없습니다',
                resetButtonTitle: '지우기',
                footer: { selectText: '선택', navigateText: '이동', closeText: '닫기' },
              },
            },
          },
        },
      },
    },
  },
})
