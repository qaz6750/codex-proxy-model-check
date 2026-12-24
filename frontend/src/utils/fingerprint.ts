import type { CheckResult } from '../api/types'

export type ModelMatch = 'match' | 'mismatch' | 'unknown'

/** Compare the requested model with the top fingerprint candidate ID, exactly as named. */
export function modelMatch(result: CheckResult | undefined): ModelMatch {
  const analysis = result?.fingerprint?.analysis
  if (!result || result.error || !analysis || !['scored', 'partial'].includes(analysis.decision))
    return 'unknown'
  const candidate = analysis.results[0]?.model
  if (!candidate || !result.model)
    return 'unknown'
  return result.model === candidate ? 'match' : 'mismatch'
}

export const matchLabels: Record<ModelMatch, string> = {
  match: '模型名一致',
  mismatch: '模型名不一致',
  unknown: '无法判断',
}
