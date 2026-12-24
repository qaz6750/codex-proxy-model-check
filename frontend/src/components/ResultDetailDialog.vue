<script setup lang="ts">
import type { CheckResult } from '@/api'
import { ZDialog, ZTag } from '@codex-proxy/ui'
import { computed, ref, watch } from 'vue'
import { listResults } from '@/api'
import { matchLabels, modelMatch } from '@/utils/fingerprint'
import { errorMessage } from '@/utils/notification'

const props = defineProps<{
  accountId: string
  resultId: string
  /** 后台任务记录显示该结果写入失败、未保存。 */
  unsaved: boolean
}>()

const open = defineModel<boolean>({ default: false })

const result = ref<CheckResult | null>(null)
const loading = ref(false)
const problem = ref<string | null>(null)

watch([open, () => props.resultId], async ([value]) => {
  if (!value)
    return
  loading.value = true
  problem.value = null
  result.value = null
  try {
    const items = await listResults(props.accountId)
    result.value = items.find(item => item.id === props.resultId) ?? null
    if (!result.value)
      problem.value = props.unsaved ? '该结果写入失败，未保存，无法查看详情' : '该结果已超出历史保留数量或大小限制'
  }
  catch (error) {
    problem.value = `加载失败：${errorMessage(error)}`
  }
  finally {
    loading.value = false
  }
}, { immediate: true })

function probability(value: number | null) {
  return value === null ? '不可用' : `${(value * 100).toFixed(1)}%`
}

function decisionLabel(value: string) {
  return ({ scored: '完整采样评分', partial: '部分采样排序', unscorable: '有效样本不足', not_model: '数字序列不符合模型采样特征' } as Record<string, string>)[value] ?? value
}

function text(value: string | number | null | undefined) {
  return value === null || value === undefined || value === '' ? '--' : String(value)
}

const fields = computed(() => {
  const item = result.value
  if (!item)
    return []
  return [
    ['账号', item.account_label],
    ['Key', item.key_name],
    ['请求模型', item.model],
    ['响应自报模型', text(item.response_model)],
    ['推理强度', item.effort ?? '不指定'],
    ['耗时', `${(item.duration_ms / 1000).toFixed(1)} 秒`],
    ['输入 / 输出 / 推理 token', `${text(item.input_tokens)} / ${text(item.output_tokens)} / ${text(item.reasoning_tokens)}`],
    ['请求 ID', text(item.request_id)],
    ['时间', new Date(item.created_at_ms).toLocaleString('zh-CN')],
  ] as const
})
</script>

<template>
  <ZDialog v-model="open" title="模型检测详情" width="56rem">
    <p v-if="loading" class="text-z-sm text-z-text-secondary">
      加载中
    </p>
    <p v-else-if="problem" class="text-z-sm text-z-text-secondary">
      {{ problem }}
    </p>
    <div v-else-if="result" class="flex flex-col gap-3 text-z-sm">
      <div v-if="result.fingerprint" class="grid grid-cols-1 gap-4 rounded-z bg-z-fill-quaternary p-4 sm:grid-cols-2">
        <div class="min-w-0">
          <p class="m-0 mb-2 text-z-xs text-z-text-secondary">
            最接近的参考模型
          </p>
          <p class="m-0 text-z-lg font-semibold break-words">
            {{ result.fingerprint.analysis.results.length ? result.fingerprint.analysis.prediction_name : '无法识别' }}
          </p>
        </div>
        <div>
          <p class="m-0 mb-2 text-z-xs text-z-text-secondary">
            参考库内置信度
          </p>
          <p class="m-0 text-z-lg font-semibold tabular-nums">
            {{ probability(result.fingerprint.analysis.probability) }}
          </p>
        </div>
      </div>
      <div class="flex items-center gap-2">
        <span class="text-z-text-secondary">结果</span>
        <ZTag :type="modelMatch(result) === 'match' ? 'success' : modelMatch(result) === 'mismatch' ? 'danger' : 'default'">
          {{ matchLabels[modelMatch(result)] }}
        </ZTag>
      </div>
      <dl class="grid grid-cols-[8rem_minmax(0,1fr)] gap-x-3 gap-y-1.5">
        <template v-for="[label, value] in fields" :key="label">
          <dt class="text-z-text-secondary">
            {{ label }}
          </dt>
          <dd class="m-0 break-all">
            {{ value }}
          </dd>
        </template>
      </dl>
      <div v-if="result.fingerprint" class="flex flex-col gap-3">
        <dl class="grid grid-cols-[8rem_minmax(0,1fr)] gap-2">
          <dt>候选模型</dt><dd>{{ result.fingerprint.analysis.prediction_name || '无法识别' }}</dd>
          <dt>模型家族</dt><dd>{{ result.fingerprint.analysis.family_prediction_name || '--' }}</dd>
          <dt>有效样本</dt><dd>{{ result.fingerprint.analysis.used_outputs }} / 3</dd>
          <dt>参考库版本</dt><dd class="break-all">
            {{ result.fingerprint.reference_built_at }}
          </dd>
          <dt>参考库内置信度</dt><dd>{{ probability(result.fingerprint.analysis.probability) }}</dd>
        </dl>
        <p class="text-z-text-secondary">
          {{ decisionLabel(result.fingerprint.analysis.decision) }}。置信度只在参考库包含的模型之间比较，不能证明模型身份。缺少样本时仅提供部分排序。
        </p>
        <p class="text-z-text-secondary">
          {{ result.fingerprint.analysis.evidence.reason }}
        </p>
        <table v-if="result.fingerprint.analysis.results.length" class="w-full text-left">
          <thead><tr><th>候选模型（前五）</th><th>排名分数</th><th>参考库内概率</th></tr></thead>
          <tbody>
            <tr v-for="candidate in result.fingerprint.analysis.results.slice(0, 5)" :key="candidate.model">
              <td>{{ candidate.display_name }}</td><td>{{ candidate.score.toFixed(3) }}</td><td>{{ probability(candidate.probability) }}</td>
            </tr>
          </tbody>
        </table>
        <details v-for="(sample, index) in result.fingerprint.samples" :key="index">
          <summary>样本 {{ index + 1 }} · {{ sample.parsed_count }} / {{ sample.expected_count }} 个数字{{ sample.error ? ' · 请求失败' : '' }}</summary>
          <p class="break-all text-z-text-secondary">
            响应自报模型：{{ sample.response_model || '--' }} · 请求 ID：{{ sample.request_id || '--' }}
          </p>
          <pre class="max-h-40 overflow-auto whitespace-pre-wrap">{{ sample.prompt }}</pre>
          <pre class="max-h-48 overflow-auto whitespace-pre-wrap">{{ sample.error || sample.answer || '（无回答）' }}</pre>
        </details>
      </div>
      <p v-else class="text-z-text-secondary">
        旧版智力检测记录，不属于模型指纹结果。
      </p>
      <div v-if="result.error" class="flex flex-col gap-1">
        <span class="text-z-text-secondary">错误原因</span>
        <pre class="m-0 rounded-z bg-z-error-container p-2 font-mono text-z-xs whitespace-pre-wrap text-z-error-on-container">{{ result.error }}</pre>
      </div>
    </div>
  </ZDialog>
</template>
