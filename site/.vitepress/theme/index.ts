import DefaultTheme from 'vitepress/theme'
import type { Theme } from 'vitepress'
import DocDownloads from './components/DocDownloads.vue'
import HomeInfographic from './components/HomeInfographic.vue'
import HudBackdrop from './components/HudBackdrop.vue'
import { h } from 'vue'
import './fonts.css'
import './style.css'

export default {
  extends: DefaultTheme,
  Layout: () => h(DefaultTheme.Layout, null, { 'layout-top': () => h(HudBackdrop) }),
  enhanceApp({ app }) {
    app.component('DocDownloads', DocDownloads)
    app.component('HomeInfographic', HomeInfographic)
  },
} satisfies Theme
