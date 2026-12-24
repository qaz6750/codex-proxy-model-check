# Dubias offline adapter

Source: https://github.com/Ikaleio/dubias
Commit: 567fb2bf8c381a30f5871a7311babc1530cb7492
SDK: sdk/rust, version 0.4.0, MIT (see LICENSE).

Scoring, feature extraction, challenge templates and reranking are unchanged.
The SDK network/cache/live request layers were removed; Detector::from_bytes
loads the bundled bank and detector. Model calls use the host SDK exclusively.
Reference data is bundled from the same upstream commit. unified_bank.json is
reduced to the metadata consumed by the decoder; shared_detector.bin is unchanged.

Conformance fixtures in ../../tests/fixtures/dubias-analyze.json are copied from
upstream sdk/conformance/analyze.json under the same MIT license.
