# Model Fingerprint Detection

A Codex Proxy RS plugin based on [Dubias](https://github.com/Ikaleio/dubias). Replaces the former reasoning-question checker with numeric-distribution model fingerprinting. See [中文说明](README.md) for build and operating instructions.

Select a billing key, requested model and accounts, then start detection. Each account receives three independent randomized numeric challenges through the host Responses API. The bundled Dubias offline scorer returns candidate models, families, ranking scores and, for three valid samples, calibrated closed-set probabilities. No replies or credentials are sent to an external scoring service.

Probabilities compare only models present in the reference bank and do not prove model identity. Partial rounds have no calibrated confidence. Insufficient or non-model-like samples produce no ranking. A response's model field is self-reported metadata.

Three accounts can run concurrently; each account's samples run sequentially. Each request has a 150-second timeout and each round a 470-second budget. Stop prevents new account rounds, while an active round finishes. Up to 20 recent rounds per account are retained, subject to the host’s 256 KiB record limit. Legacy question state is ignored; legacy records are labeled separately in details.

The existing plugin ID `shiceai.intelligence-check` is retained for installation updates. Requires host `>=3.37.0, <4.0.0` and Linux.

The project is Apache-2.0 licensed. The vendored Dubias offline scorer is MIT licensed; see [provenance](backend/vendor/lmfpd/UPSTREAM.md) and its [license](backend/vendor/lmfpd/LICENSE).
