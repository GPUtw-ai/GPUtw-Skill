import DefaultTheme from 'vitepress/theme'
import type { Theme } from 'vitepress'
import DocDownloads from './components/DocDownloads.vue'
import HomeInfographic from './components/HomeInfographic.vue'
import HudBackdrop from './components/HudBackdrop.vue'
import SiteFooter from './components/SiteFooter.vue'
import { h } from 'vue'
import './fonts.css'
import './style.css'

export default {
  extends: DefaultTheme,
  Layout: () =>
    h(DefaultTheme.Layout, null, {
      'layout-top': () => h(HudBackdrop),
      'doc-after': () => h(SiteFooter, { placement: 'doc' }),
      'layout-bottom': () => h(SiteFooter, { placement: 'page' }),
    }),
  enhanceApp({ app }) {
    app.component('DocDownloads', DocDownloads)
    app.component('HomeInfographic', HomeInfographic)
  },
} satisfies Theme
