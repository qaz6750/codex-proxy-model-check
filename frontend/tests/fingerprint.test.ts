import type { CheckResult } from '../src/api/types.ts'
import assert from 'node:assert/strict'
import test from 'node:test'
import { modelMatch } from '../src/utils/fingerprint.ts'

function sample(requested: string, candidate: string, decision = 'scored') {
  return { model: requested, error: null, fingerprint: { analysis: { decision, results: candidate ? [{ model: candidate }] : [] } } } as CheckResult
}

test('历史按请求模型与候选 ID 比较，不按检测是否成功着色', () => {
  assert.equal(modelMatch(sample('gpt-a', 'gpt-a')), 'match')
  assert.equal(modelMatch(sample('gpt-a', 'gpt-b')), 'mismatch')
  assert.equal(modelMatch(sample('gpt-a', 'gpt-a', 'partial')), 'match')
  assert.equal(modelMatch(sample('gpt-a', '', 'unscorable')), 'unknown')
  assert.equal(modelMatch(sample('gpt-a', 'gpt-a', 'not_model')), 'unknown')
  assert.equal(modelMatch(undefined), 'unknown')
  assert.equal(modelMatch({ ...sample('gpt-a', 'gpt-a'), error: '请求失败' }), 'unknown')
  assert.equal(modelMatch({ model: 'gpt-a' } as CheckResult), 'unknown')
})
