# Model Fingerprint Detection

A Codex Proxy RS plugin based on [Dubias](https://github.com/Ikaleio/dubias). Replaces the former reasoning-question checker with numeric-distribution model fingerprinting. See [中文说明](README.md) for build and operating instructions.

Select a billing key, requested model and accounts, then start detection. Each account receives three independent randomized numeric challenges through the host Responses API. The bundled Dubias offline scorer returns candidate models, families, ranking scores and, for three valid samples, calibrated closed-set probabilities. No replies or credentials are sent to an external scoring service.

Probabilities compare only models present in the reference bank and do not prove model identity. Partial rounds have no calibrated confidence. Insufficient or non-model-like samples produce no ranking. A response's model field is self-reported metadata.

Three accounts can run concurrently; each account's samples run sequentially. Each request has a 150-second timeout and each round a 470-second budget. Stop prevents new account rounds, while an active round finishes. Up to 20 recent rounds per account are retained, subject to the host’s 256 KiB record limit. Legacy question state is ignored; legacy records are labeled separately in details.

The existing plugin ID `shiceai.intelligence-check` is retained for installation updates. Requires host `>=3.70.0, <4.0.0` and Linux. The SDK and packaging CLI are pinned to the same host v3.70.0 commit and use RPC protocol 9. Install the pinned CLI using the [build instructions](README.md#构建与验证) before packaging.

Host v3.70.0 reports `package_unloadable` for older packages using RPC protocol 7. Install a rebuilt and repackaged version; changing only the manifest protocol number does not update the binary's wire protocol.

The `CI` GitHub Actions workflow builds an installable package on pushes to `main`, pull requests, or manual runs. Download the `ci-plugin-x86_64-unknown-linux-gnu` artifact from a successful run and extract the package and SHA-256 file. CI and release packages are built on Ubuntu 22.04 and require glibc 2.34 or newer.

The project is Apache-2.0 licensed. The vendored Dubias offline scorer is MIT licensed; see [provenance](backend/vendor/lmfpd/UPSTREAM.md) and its [license](backend/vendor/lmfpd/LICENSE).
