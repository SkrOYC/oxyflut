---
id: ADR-0012
status: accepted
date: 2026-12-02
certainty: settled
evidence:
  kind: ruling
  ref: ".constitution/reports/2026-12-02-interview-techspec.md"
  date: 2026-12-02
  note: The owner favored one repository and chose Dart-free as the only supported engine configuration.
---

# Maintain the Dart-free Flutter patch series in Oxyflut

## Context

The pinned upstream Flutter embedder links Dart. The Linux x64 feasibility probe retained Flutter’s shell, animator, and rasterizer, then drove a headless frame callback through an injected controller. The patch also passed link-input and binary inspection for Dart runtime code. [Stock-engine feasibility](../../spikes/SPK-OXY-F001.md) · [Patched-engine proof](../../spikes/SPK-OXY-OD005.md)

## Decision

Maintain an ordered patch series and its source manifest under `native/engine-bridge/flutter-engine/`. The qualification lock identifies the reconstructed Flutter commit and the Oxyflut adapter commit separately. The source manifest owns patch replay inputs. The active lock binds completed source identities at measurement admission. [Qualification lock](../../../qualification/contracts/qualification-lock.json) · [Environment readiness](ADR-0011-environment-sequenced-readiness.md)

Rust owns the application runtime and product policy. Retain Flutter’s native shell, animator, rasterizer, and frame pipeline. Use a language-neutral controller inside the engine and the existing Oxyflut C application binary interface (ABI) at the bridge. Support the patched engine in one configuration with `flutter_enable_dart=false`. Use stock Flutter for comparisons that require a Dart-enabled control. [Substrate C ABI](ADR-0004-substrate-c-abi.md) · [Owner’s interview](../../reports/2026-12-02-interview-techspec.md#supported-engine-configuration)

### Patch series manifest

Store the replay inputs in `native/engine-bridge/flutter-engine/series.json` as UTF-8 JSON with the following fields.

| Field | Required value |
| --- | --- |
| `schemaVersion` | Integer `1`. |
| `upstreamCommit` | Full Git SHA-1 of the parent. Use the frozen `sourcePins.flutterEngine.commit`. |
| `patches` | Nonempty array in application order. Each entry has a unique repository-relative `path` under `native/engine-bridge/flutter-engine/patches/` and the `sha256` of the exact patch bytes. |
| `tree` | Full Git SHA-1 of the tree after patch application. |
| `commit` | Full Git SHA-1 of the reconstructed engine commit. |
| `commitMetadata` | Fixed `name`, `email`, `unixSeconds`, and `message`. Use the same identity and UTC timestamp for the author and committer. Store the UTF-8 commit message with one final LF. |

Use lowercase hexadecimal digests. Accept regular patch files within the declared directory and reject duplicate paths or paths that escape it. Preserve upstream notices and attribution in the patch series.

### Locked source reconstruction

Use `zsh native/engine-bridge/flutter-engine/prepare.zsh WORK_DIR` to create a clean detached engine checkout at `WORK_DIR/flutter`. `WORK_DIR` is a fresh, absolute, disk-backed directory. The command exits nonzero on failure and leaves a successful checkout at the verified commit for the caller.

1. Use the pinned Flutter repository and verify the exact upstream parent. Start from a clean SHA-1 checkout with isolated Git configuration and disabled line-ending conversion.
2. Check every patch digest before applying the series. Apply the patches in order to the index and worktree using `git apply --index`. Require exact application without three-way fallback.
3. Verify the tree from `git write-tree`. Create one unsigned commit with `git commit-tree`, the single upstream parent, and the manifest metadata. Use UTF-8 and the fixed UTC timestamp for both Git identities.
4. Verify the resulting commit against the manifest and detach the checkout at that commit. Require a clean worktree. When the qualification lock binds a completed fork commit, require that commit to match before building.

Keep the engine checkout and the adapter source at their own immutable commits when collecting source archives. Stage any integration build inputs in a separate build directory. Capture tool identities, generated GN arguments, and artifact digests under the existing qualification evidence rules. [Git apply](https://github.com/git/git/blob/v2.56.1/Documentation/git-apply.adoc) · [Git commit creation](https://github.com/git/git/blob/v2.56.1/Documentation/git-commit-tree.adoc) · [Object-specific source archives](../../spikes/SPK-OXY-B001.md#input-method-editor-qualification-corpus)

### Implementation and verification boundary

Start maintained candidate work after Wayland candidate-implementation readiness. Keep the series under the guarded native bridge tree so the source-admission check covers it. On the Linux x64 reference host, replay the series into two clean checkouts. Verify the same tree and commit, and exercise rejection of a wrong parent, modified patch, or wrong expected identity.

Build the private native engine core from the verified source. Use the pinned dependencies and toolchain to audit the native target’s dependency graph, actual link inputs, and stripped and unstripped binaries for Dart runtime code. Exercise the retained shell and animator with a native test controller and a headless frame request. Require the frame callback on the UI task runner and clean teardown within the probe’s timeout. Keep the test entry separate from the exported bridge ABI.

The integrated bridge build consumes the same manifest, preparation command, and private engine target. Audit its own linked artifact and verify `OxySubstrateGetApi` against the existing ABI. Wayland presentation and surfaceless pixels have separate acceptance checks. Comparable measurements also require measurement readiness. [Dart-free engine proof](../../spikes/SPK-OXY-OD005.md) · [Native build guidelines](../guidelines.md#native-boundaries-and-candidate-builds)

## Alternatives considered

An independently versioned Flutter fork could supply a retained commit directly. It would give engine changes a separate review and simplify source acquisition. The in-tree series gives Oxyflut one review for related engine and bridge changes. It requires exact replay of the commit metadata, which the locked build can verify against the manifest. [Independent designs and owner preference](../../reports/2026-12-02-interview-techspec.md#maintained-engine-source)

## Consequences

An upgrade updates the pinned parent, the reviewed patch series, and the expected source identities together. Both prescribed Flutter upgrade transitions remain part of qualification. The scratch evidence supports the engine boundary. The maintained build, native bridge, and Wayland behavior each settle through their own acceptance evidence. [Qualification policy](../../prd/qualification-policy.md)
