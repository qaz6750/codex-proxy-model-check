<script setup lang="ts">
import type { CheckResult, Recent } from '@/api'
import { computed } from 'vue'
import { matchLabels, modelMatch } from '@/utils/fingerprint'

const props = defineProps<{
  recent: Recent[]
  results?: CheckResult[]
}>()

const emit = defineEmits<{
  open: [resultId: string]
}>()

const SLOTS = 20
const colors = {
  match: 'bg-z-success',
  mismatch: 'bg-z-error',
  unknown: 'bg-z-text-tertiary',
}
const byId = computed(() => new Map(props.results?.map(item => [item.id, item]) ?? []))

// Only display actual history; avoid nineteen empty marks obscuring a single result.
const cells = computed(() => props.recent.slice(0, SLOTS).reverse())

function title(item: Recent) {
  return `${matchLabels[modelMatch(byId.value.get(item.id))]} · ${new Date(item.created_at_ms).toLocaleString('zh-CN')}`
}
</script>

<template>
  <div class="flex flex-wrap items-center gap-1" role="list" aria-label="最近 20 次检测结果">
    <template v-for="(item, index) in cells" :key="item?.id ?? `empty-${index}`">
      <button
        v-if="item"
        type="button"
        role="listitem"
        class="size-3 cursor-pointer rounded-sm transition-opacity hover:opacity-70 focus-visible:outline-2 focus-visible:outline-offset-2"
        :class="colors[modelMatch(byId.get(item.id))]"
        :title="title(item)"
        :aria-label="title(item)"
        @click="emit('open', item.id)"
      />
    </template>
  </div>
</template>
