<script setup lang="ts">
import { useId } from 'vue';
import type { ThemeMode } from '../theme';

defineProps<{ mode: ThemeMode }>();
const id = useId();
</script>

<template>
  <svg viewBox="0 0 240 96" preserveAspectRatio="xMidYMid slice" aria-hidden="true" focusable="false">
    <defs>
      <clipPath :id="id + '-split'"><path d="M136 0H240V96H104Z" /></clipPath>
      <linearGradient :id="id + '-light'" x2="0" y2="1">
        <stop stop-color="#94ceff" />
        <stop offset=".52" stop-color="#ffecd0" />
        <stop offset=".66" stop-color="#ffd5a5" />
        <stop offset="1" stop-color="#7bbbea" />
      </linearGradient>
      <linearGradient :id="id + '-dark'" x2="0" y2="1">
        <stop stop-color="#131c49" />
        <stop offset=".42" stop-color="#5057af" />
        <stop offset=".66" stop-color="#de9eed" />
        <stop offset="1" stop-color="#394999" />
      </linearGradient>
      <path :id="id + '-pine'" d="M0 0L-3 9H-1.5L-5 16H-3L-7 24H7L3 16H5L1.5 9H3Z" />
      <g :id="id + '-shore'">
        <path d="M0 61L22 58 44 66 63 76 92 82 69 84 104 88 124 96H0ZM240 52L226 60 219 62 208 70 195 73 180 79 202 81 176 84 152 92 130 96H240Z" />
        <use :href="'#' + id + '-pine'" x="14" y="39" />
        <use :href="'#' + id + '-pine'" x="35" y="48" />
        <use :href="'#' + id + '-pine'" transform="translate(45 56) scale(.6)" />
        <use :href="'#' + id + '-pine'" transform="translate(202 59) scale(.7)" />
        <use :href="'#' + id + '-pine'" x="215" y="45" />
        <use :href="'#' + id + '-pine'" transform="translate(229 31) scale(1.45)" />
      </g>
    </defs>
    <g v-for="tone in mode === 'auto' ? ['light', 'dark'] : [mode]" :key="tone" :clip-path="mode === 'auto' && tone === 'dark' ? 'url(#' + id + '-split)' : undefined">
      <rect width="240" height="96" :fill="'url(#' + id + '-' + tone + ')'" />
      <g v-if="tone === 'light'">
        <circle cx="84" cy="33" r="22" fill="#fff4cc" opacity=".35" />
        <circle cx="84" cy="33" r="14" fill="#fffbe1" />
        <path fill="#fff" opacity=".65" d="M0 25H65L45 23 29 19 0 18ZM104 34H178L148 30 131 32ZM180 15H240V9L211 11Z" />
        <path fill="none" stroke="#5178a0" stroke-linecap="round" d="M116 17l4 2 4-3m5-4 3 2 3-2m-1 9 2 1 2-2" />
      </g>
      <g v-else fill="#fff6de">
        <path d="M158 13a13 13 0 1 0 12 19 15 15 0 0 1-12-19" />
        <path d="M70 19l1 3 3 1-3 1-1 3-1-3-3-1 3-1ZM194 9l1 3 3 1-3 1-1 3-1-3-3-1 3-1Z" />
        <path
          stroke="currentColor"
          stroke-width="1.6"
          stroke-linecap="round"
          color="#ebedff"
          d="M22 14h.1M51 7h.1M104 29h.1M88 11h.1M122 9h.1M135 25h.1M174 8h.1M183 32h.1M218 18h.1M231 8h.1" />
        <path opacity=".72" d="M59 36L111 9 62 36ZM178 27L205 15 180 27Z" />
      </g>
      <path :fill="tone === 'light' ? '#a6bbdf' : '#7066b8'" d="M0 62V41L42 53 61 46 83 54 117 38 136 48 155 43 175 52 202 32 240 52V62Z" />
      <path :fill="tone === 'light' ? '#769dd2' : '#44468e'" d="M0 29L38 44 59 55 80 58 99 63H0ZM118 63L144 54 161 56 183 45 195 47 240 21V63Z" />
      <path :fill="tone === 'light' ? '#487ab3' : '#2a3274'" d="M0 39L29 51 46 54 58 62 83 66H0ZM240 34L202 55 179 58 170 63 150 66H240Z" />
      <path stroke="white" opacity=".52" stroke-linecap="round" d="M79 69h33m-18 4h28m-51 4h21m47-8h31m-45 5h20m-35 6h28m-11 7h25m-55-3h10" />
      <use :href="'#' + id + '-shore'" :fill="tone === 'light' ? '#28558c' : '#131c48'" />
    </g>
  </svg>
</template>
