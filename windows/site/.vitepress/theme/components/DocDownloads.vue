<script setup lang="ts">
import { computed } from 'vue'
import { useData, withBase } from 'vitepress'
import { LOCALES, pageDownload } from '../../shared.mjs'

declare const __DOCS_VERSION__: string

const LABELS: Record<string, { title: string; md: string; pdf: string }> = {
  en: { title: 'Download this page', md: 'Markdown', pdf: 'PDF' },
  'zh-TW': { title: '下載本頁', md: 'Markdown', pdf: 'PDF' },
  ja: { title: 'このページをダウンロード', md: 'Markdown', pdf: 'PDF' },
  ko: { title: '이 페이지 다운로드', md: 'Markdown', pdf: 'PDF' },
}

const { page } = useData()

const target = computed(() => {
  const path = page.value.relativePath.replace(/\.md$/, '')
  const locale =
    LOCALES.find((candidate) => candidate.prefix && path.startsWith(candidate.prefix)) ??
    LOCALES[0]
  const slug = path.slice(locale.prefix.length)
  return {
    labels: LABELS[locale.code],
    md: withBase('/' + pageDownload(locale.code, __DOCS_VERSION__, slug, 'md')),
    pdf: withBase('/' + pageDownload(locale.code, __DOCS_VERSION__, slug, 'pdf')),
  }
})
</script>

<template>
  <div class="doc-downloads" role="group" :aria-label="target.labels.title">
    <span class="doc-downloads__label">{{ target.labels.title }}</span>
    <a class="doc-downloads__button" :href="target.md" download target="_blank">
      <span class="doc-downloads__ext">.md</span>{{ target.labels.md }}
    </a>
    <a class="doc-downloads__button" :href="target.pdf" download target="_blank">
      <span class="doc-downloads__ext">.pdf</span>{{ target.labels.pdf }}
    </a>
  </div>
</template>
