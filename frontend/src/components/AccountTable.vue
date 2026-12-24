<script setup lang="ts">
import type { TableColumn } from '@codex-proxy/ui'
import type { Account, CheckResult } from '@/api'
import type { RowStatus } from '@/composables/useIntelligenceCheck'
import { ZButton, ZCheckbox, ZTable, ZTag } from '@codex-proxy/ui'
import { computed, ref, watch } from 'vue'
import { listResults } from '@/api'
import ResultBar from './ResultBar.vue'

const props = defineProps<{
  accounts: Account[]
  selected: Set<string>
  rowStatus: Record<string, RowStatus>
  running: boolean
  loading: boolean
}>()

const emit = defineEmits<{
  toggle: [accountId: string, checked: boolean]
  toggleAll: [checked: boolean]
  open: [accountId: string, resultId: string]
}>()

const columns: TableColumn<Account>[] = [
  { key: 'select', kind: 'custom', width: 44, fixedWidth: true, hideable: false },
  { key: 'label', label: '账号', kind: 'identity', minWidth: 180, hideable: false },
  { key: 'plan_type', label: '账号类型', kind: 'meta', width: 110, fixedWidth: true, emptyText: '--' },
  { key: 'prediction', label: '指纹识别结果', kind: 'custom', minWidth: 240, hideable: false },
  { key: 'confidence', label: '参考库内置信度', kind: 'custom', width: 150, fixedWidth: true },
  { key: 'last', label: '最近检测 / 历史', kind: 'custom', minWidth: 180 },
  { key: 'actions', label: '操作', kind: 'actions', width: 112, fixedWidth: true },
]

const latest = ref<Record<string, CheckResult>>({})
const histories = ref<Record<string, CheckResult[]>>({})
const problems = ref<Record<string, string>>({})
let generation = 0

// Fetch only newly observed saved results, both after page load and during job polling.
watch(() => props.accounts.map(account => `${account.id}:${account.recent[0]?.id ?? ''}`).join('|'), async () => {
  const current = ++generation
  const requests = props.accounts.filter(account => account.recent[0] && latest.value[account.id]?.id !== account.recent[0].id)
  await Promise.allSettled(requests.map(async (account) => {
    const id = account.recent[0]!.id
    delete problems.value[account.id]
    try {
      const items = await listResults(account.id)
      if (current !== generation)
        return
      histories.value[account.id] = items
      const result = items.find(item => item.id === id)
      if (result)
        latest.value[account.id] = result
      else
        problems.value[account.id] = '结果未保存或已过期'
    }
    catch {
      if (current === generation)
        problems.value[account.id] = '摘要加载失败，请查看详情'
    }
  }))
}, { immediate: true })

function resultFor(account: Account) {
  const item = latest.value[account.id]
  return item?.id === account.recent[0]?.id ? item : undefined
}

function prediction(account: Account) {
  const item = resultFor(account)
  if (problems.value[account.id])
    return problems.value[account.id]
  if (item?.fingerprint)
    return item.fingerprint.analysis.results.length ? item.fingerprint.analysis.prediction_name : '无法识别'
  if (item)
    return item.verdict === 'error' ? '检测出错' : '旧版智力检测记录'
  return account.recent.length ? '加载结果…' : '尚未检测'
}

function confidence(account: Account) {
  const analysis = resultFor(account)?.fingerprint?.analysis
  if (analysis?.probability !== null && analysis?.probability !== undefined)
    return `${(analysis.probability * 100).toFixed(1)}%`
  return analysis?.decision === 'partial' ? '部分采样 · 无置信度' : '暂无置信度'
}

const allSelected = computed(() => props.accounts.length > 0 && props.selected.size === props.accounts.length)
const someSelected = computed(() => props.selected.size > 0 && !allSelected.value)

function lastCheck(account: Account) {
  const latest = account.recent[0]
  return latest ? new Date(latest.created_at_ms).toLocaleString('zh-CN') : '--'
}

function status(account: Account) {
  const value = props.rowStatus[account.id]
  if (value === 'queued')
    return '排队中'
  if (value === 'running')
    return '检测中'
  return value ? value.note : account.recent.length ? '已完成' : '待检测'
}
</script>

<template>
  <ZTable :columns="columns" :data="accounts" row-key="id" :loading="loading" empty-text="没有已启用的 OpenAI 账号">
    <template #header-select>
      <ZCheckbox
        :model-value="allSelected"
        :indeterminate="someSelected"
        :disabled="running || accounts.length === 0"
        aria-label="全选账号"
        @update:model-value="emit('toggleAll', $event)"
      />
    </template>
    <template #select="{ row }">
      <ZCheckbox
        :model-value="selected.has(row.id)"
        :disabled="running"
        :aria-label="`选择 ${row.label}`"
        @update:model-value="emit('toggle', row.id, $event)"
      />
    </template>
    <template #prediction="{ row }">
      <div class="flex min-w-0 flex-col gap-1.5 py-1">
        <span class="text-z-base font-semibold break-words">{{ prediction(row) }}</span>
        <span v-if="resultFor(row)?.error" class="max-w-72 truncate text-z-xs text-z-error" :title="resultFor(row)?.error ?? ''">{{ resultFor(row)?.error }}</span>
        <ZTag v-if="rowStatus[row.id]" :type="rowStatus[row.id] === 'running' ? 'primary' : 'default'" class="self-start">
          {{ status(row) }}
        </ZTag>
      </div>
    </template>
    <template #confidence="{ row }">
      <span :class="resultFor(row)?.fingerprint?.analysis.probability != null ? 'text-z-lg font-semibold tabular-nums' : 'text-z-xs text-z-text-secondary'">
        {{ confidence(row) }}
      </span>
    </template>
    <template #last="{ row }">
      <div class="flex flex-col gap-2">
        <span class="text-z-xs text-z-text-secondary">{{ lastCheck(row) }}</span>
        <ResultBar :recent="row.recent" :results="histories[row.id]" @open="emit('open', row.id, $event)" />
      </div>
    </template>
    <template #actions="{ row }">
      <ZButton size="small" :disabled="!row.recent.length" @click="emit('open', row.id, row.recent[0]!.id)">
        查看详情
      </ZButton>
    </template>
  </ZTable>
</template>
