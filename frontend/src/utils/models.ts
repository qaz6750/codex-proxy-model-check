// 默认请求模型；指纹评分不以此名称作为真实身份依据。
export const DEFAULT_MODEL = 'gpt-6-astra'

/** 优先保留仍可用的已选模型，其次 gpt-6-astra，最后取列表第一个。 */
export function pickModel(models: readonly string[], current: string | null): string | null {
  if (current && models.includes(current))
    return current
  if (models.includes(DEFAULT_MODEL))
    return DEFAULT_MODEL
  return models[0] ?? null
}
