<script setup lang="ts">
import { computed } from 'vue'
import { useData } from 'vitepress'
import { LOCALES } from '../../shared.mjs'

const TEXT: Record<string, { notice: string; author: string; ai: string }> = {
  en: {
    notice:
      'Unofficial application. This project is not made, endorsed or supported by GPUtw. It only packages the official GPUtw MCP server for Windows.',
    author: 'Author: CXPh03n1x (FHSH)',
    ai: 'AI Usage Announcement: built with the help of Codex and Claude.',
  },
  'zh-TW': {
    notice: '非官方應用程式。本專案並非由 GPUtw 開發、背書或提供支援，只是把 GPUtw 官方 MCP 伺服器包裝成 Windows 版本。',
    author: '作者：CXPh03n1x (FHSH)',
    ai: 'AI 使用聲明：使用 Codex 及 Claude 協助建置。',
  },
  ja: {
    notice:
      '非公式アプリケーションです。本プロジェクトは GPUtw が開発・承認・サポートしているものではなく、GPUtw 公式 MCP サーバーを Windows 向けにパッケージしたものです。',
    author: '作者：CXPh03n1x (FHSH)',
    ai: 'AI 利用について：Codex と Claude の支援を受けて構築しました。',
  },
  ko: {
    notice:
      '비공식 애플리케이션입니다. 이 프로젝트는 GPUtw가 만들거나 보증하거나 지원하지 않으며, GPUtw 공식 MCP 서버를 Windows용으로 패키징한 것입니다.',
    author: '작성자: CXPh03n1x (FHSH)',
    ai: 'AI 사용 고지: Codex와 Claude의 도움을 받아 제작했습니다.',
  },
}

// 'doc' sits under the page content of sidebar pages; 'page' is the full-width footer
// for pages without a sidebar (home, 404).
const props = defineProps<{ placement: 'doc' | 'page' }>()

const { lang, frontmatter, page } = useData()
const visible = computed(
  () => props.placement === 'doc' || frontmatter.value.layout === 'home' || page.value.isNotFound,
)
const text = computed(() => TEXT[(LOCALES.find((l) => l.lang === lang.value) ?? LOCALES[0]).code])
</script>

<template>
  <footer v-if="visible" class="site-footer" :class="`site-footer--${placement}`">
    <p class="site-footer__notice">{{ text.notice }}</p>
    <p class="site-footer__meta">
      <span>{{ text.author }}</span>
      <span class="site-footer__sep" aria-hidden="true">·</span>
      <span>{{ text.ai }}</span>
    </p>
  </footer>
</template>
