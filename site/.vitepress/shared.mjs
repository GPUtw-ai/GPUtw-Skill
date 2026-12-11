// Browser-safe part of the page list: locales and download file names.
// pages.mjs re-exports everything here for the Node scripts.

/** `code` is the language tag in file names; `prefix` is the URL path of the locale. */
export const LOCALES = [
  { code: 'en', key: 'root', prefix: '', lang: 'en-US', label: 'English' },
  { code: 'zh-TW', key: 'zh-TW', prefix: 'zh-TW/', lang: 'zh-TW', label: '繁體中文' },
  { code: 'ja', key: 'ja', prefix: 'ja/', lang: 'ja', label: '日本語' },
  { code: 'ko', key: 'ko', prefix: 'ko/', lang: 'ko', label: '한국어' },
]

/** Sidebar groups in reading order. Every page exists in every locale. */
export const SECTIONS = [
  {
    title: { en: 'Guide', 'zh-TW': '使用指南', ja: 'ガイド', ko: '가이드' },
    pages: [
      { slug: 'guide/getting-started', title: { en: 'Quick start', 'zh-TW': '快速開始', ja: 'クイックスタート', ko: '빠른 시작' } },
      { slug: 'guide/api-keys', title: { en: 'API keys', 'zh-TW': 'API 金鑰', ja: 'API キー', ko: 'API 키' } },
      { slug: 'guide/skill', title: { en: 'GPUtw Skill', 'zh-TW': 'GPUtw Skill', ja: 'GPUtw Skill', ko: 'GPUtw Skill' } },
      { slug: 'guide/notification-area', title: { en: 'Notification area', 'zh-TW': '通知區域', ja: '通知領域', ko: '알림 영역' } },
      { slug: 'guide/security', title: { en: 'Security notes', 'zh-TW': '安全注意事項', ja: 'セキュリティ', ko: '보안 참고 사항' } },
    ],
  },
  {
    title: { en: 'Reference', 'zh-TW': '參考', ja: 'リファレンス', ko: '참고' },
    pages: [
      { slug: 'reference/cli', title: { en: 'Command line', 'zh-TW': '命令列', ja: 'コマンドライン', ko: '명령줄' } },
      { slug: 'reference/architecture', title: { en: 'Architecture', 'zh-TW': '架構', ja: '構成', ko: '구조' } },
      { slug: 'reference/upstream-updates', title: { en: 'Upstream updates', 'zh-TW': '上游更新', ja: '公式リリースの更新', ko: '업스트림 업데이트' } },
      { slug: 'reference/build-and-test', title: { en: 'Build and test', 'zh-TW': '建置與測試', ja: 'ビルドとテスト', ko: '빌드와 테스트' } },
    ],
  },
  {
    title: { en: 'Releases', 'zh-TW': '版本', ja: 'リリース', ko: '릴리스' },
    pages: [
      { slug: 'changelog', title: { en: 'Changelog', 'zh-TW': '版本紀錄', ja: '変更履歴', ko: '변경 기록' }, generated: true },
    ],
  },
]

const flat = (slug) => slug.replace(/\//g, '-')

/** Paths are relative to the site root (no leading slash, no base). */
export function fullDownload(code, version, ext) {
  return `downloads/GPUtw-MCP-docs-${code}-${version}.${ext}`
}

export function pageDownload(code, version, slug, ext) {
  return `downloads/${code}/GPUtw-MCP-docs-${code}-${version}-${flat(slug)}.${ext}`
}

