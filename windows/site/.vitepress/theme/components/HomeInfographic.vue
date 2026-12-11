<script setup lang="ts">
import { useData, withBase } from 'vitepress'

// Four panels from the page's frontmatter, in reading order.
interface Block {
  code: string
  title: string
  lead: string
  points: string[]
  link: string
  linkText: string
}

const { frontmatter } = useData()
const blocks = (frontmatter.value.infographic?.blocks ?? []) as Block[]
const heading = frontmatter.value.infographic?.heading as string | undefined
const flow = frontmatter.value.infographic?.flow as string[] | undefined
</script>

<template>
  <section class="infographic" :aria-label="heading">
    <h2 v-if="heading" class="infographic__heading">{{ heading }}</h2>
    <ol v-if="flow" class="infographic__flow">
      <li v-for="(step, index) in flow" :key="index" class="infographic__flow-step">
        <span class="infographic__flow-text">{{ step }}</span>
      </li>
    </ol>
    <ol class="infographic__grid">
      <li v-for="(block, index) in blocks" :key="block.code" class="infographic__panel">
        <div class="infographic__index" aria-hidden="true">0{{ index + 1 }}</div>
        <div class="infographic__hex" aria-hidden="true" />
        <p class="infographic__code">{{ block.code }}</p>
        <h3 class="infographic__title">{{ block.title }}</h3>
        <p class="infographic__lead">{{ block.lead }}</p>
        <ul class="infographic__points">
          <li v-for="point in block.points" :key="point" v-html="point" />
        </ul>
        <a class="infographic__link" :href="withBase(block.link)">{{ block.linkText }} →</a>
      </li>
    </ol>
  </section>
</template>
