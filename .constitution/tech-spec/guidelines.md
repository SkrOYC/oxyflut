---
verification_commands:
  - name: "docs"
    label: "Check repository Markdown and preserve digest-pinned fixtures"
    command: "prettier --prose-wrap never --check '**/*.md' '!target/**' '!.devenv/**' '!qualification/fixtures/**' '!.constitution/tasks/critical-path.md'"
    exists: true
  - name: "format"
    label: "Check workspace Rust formatting"
    command: "cargo +1.98.0 fmt --all --check"
    exists: true
  - name: "lint"
    label: "Check workspace Clippy lints"
    command: "cargo +1.98.0 clippy --workspace --all-targets --all-features -- -D warnings"
    exists: true
  - name: "test"
    label: "Run the workspace tests"
    command: "cargo +1.98.0 test --workspace --all-features"
    exists: true
  - name: "test"
    label: "Run all-feature tests for oxyflut"
    command: "cargo +1.98.0 test -p oxyflut --all-features"
    exists: true
  - name: "test"
    label: "Run all-feature tests for oxyflut-diagnostics"
    command: "cargo +1.98.0 test -p oxyflut-diagnostics --all-features"
    exists: true
  - name: "test"
    label: "Run all-feature tests for oxyflut-layout"
    command: "cargo +1.98.0 test -p oxyflut-layout --all-features"
    exists: true
  - name: "test"
    label: "Run all-feature tests for oxyflut-platform"
    command: "cargo +1.98.0 test -p oxyflut-platform --all-features"
    exists: true
  - name: "test"
    label: "Run all-feature tests for oxyflut-runtime"
    command: "cargo +1.98.0 test -p oxyflut-runtime --all-features"
    exists: true
  - name: "test"
    label: "Run all-feature tests for oxyflut-scene"
    command: "cargo +1.98.0 test -p oxyflut-scene --all-features"
    exists: true
  - name: "test"
    label: "Run all-feature tests for oxyflut-substrate"
    command: "cargo +1.98.0 test -p oxyflut-substrate --all-features"
    exists: true
  - name: "test"
    label: "Run all-feature tests for oxyflut-text"
    command: "cargo +1.98.0 test -p oxyflut-text --all-features"
    exists: true
  - name: "lint"
    label: "Check dependency licenses, bans, and sources"
    command: "cargo +1.98.0 deny check licenses bans sources"
    exists: true
  - name: "other"
    label: "Validate the qualification contracts and cross-file evidence"
    command: "cargo +1.98.0 run -p xtask -- contracts validate"
    exists: true
  - name: "other"
    label: "Verify one repository-relative evidence artifact"
    command: "cargo +1.98.0 run -p xtask -- evidence verify PATH"
    exists: true
  - name: "other"
    label: "Verify staged external contract snapshots offline"
    command: "cargo +1.98.0 run -p xtask -- external-contracts verify"
    exists: true
  - name: "other"
    label: "Validate one candidate-neutral capability baseline"
    command: "cargo +1.98.0 run -p xtask -- baseline validate --input PATH"
    exists: true
  - name: "other"
    label: "Publish the canonical candidate-neutral capability baseline"
    command: "cargo +1.98.0 run -p xtask -- baseline validate --input qualification/fixtures/baselines/approved-capability-baseline.json --output qualification/evidence/baselines"
    exists: true
  - name: "other"
    label: "Validate one raw measurement or sample-validity record"
    command: "cargo +1.98.0 run -p xtask -- measurement validate --input PATH"
    exists: true
  - name: "probe"
    label: "Capture a reference-environment evidence pair"
    command: "cargo +1.98.0 run -p xtask -- environment inspect --environment ENVIRONMENT --output PATH"
    exists: true
  - name: "probe"
    label: "Capture the Wayland reference projection with its pinned inspection tool"
    command: "nix shell github:NixOS/nixpkgs/56c02bc00adcf003215cc4bd996d6efaf4cff188#wayland-utils --command cargo +1.98.0 run -p xtask -- environment inspect --environment wayland --output qualification/evidence/environments/wayland/projection.json"
    exists: true
  - name: "probe"
    label: "Capture the X11 reference projection with its pinned inspection tool"
    command: "nix shell github:NixOS/nixpkgs/56c02bc00adcf003215cc4bd996d6efaf4cff188#xdpyinfo --command cargo +1.98.0 run -p xtask -- environment inspect --environment x11 --output qualification/evidence/environments/x11/projection.json"
    exists: true
  - name: "probe"
    label: "Report candidate-implementation readiness for the active global lock"
    command: "cargo +1.98.0 run -p xtask -- lock status --gate candidate-implementation"
    exists: true
  - name: "probe"
    label: "Report measurement readiness for the active global lock"
    command: "cargo +1.98.0 run -p xtask -- lock status --gate measurement"
    exists: true
  - name: "probe"
    label: "Report candidate-implementation readiness for one environment under lock v7"
    command: "cargo +1.98.0 run -p xtask -- lock status --gate candidate-implementation --environment ENVIRONMENT"
    exists: false
    owner: "OXY-N015"
  - name: "probe"
    label: "Report Wayland candidate-implementation readiness under lock v7"
    command: "cargo +1.98.0 run -p xtask -- lock status --gate candidate-implementation --environment wayland"
    exists: false
    owner: "OXY-N015"
  - name: "probe"
    label: "Report X11 candidate-implementation readiness under lock v7"
    command: "cargo +1.98.0 run -p xtask -- lock status --gate candidate-implementation --environment x11"
    exists: false
    owner: "OXY-N015"
  - name: "probe"
    label: "Report measurement readiness for one environment under lock v7"
    command: "cargo +1.98.0 run -p xtask -- lock status --gate measurement --environment ENVIRONMENT"
    exists: false
    owner: "OXY-N015"
  - name: "probe"
    label: "Generate the six-fixture null-substrate Wayland layout suite"
    command: "cargo +1.98.0 run -p oxyflut-layout --release --locked --example layout_prequalification -- --lock qualification/evidence/layout-prequalification/lock-snapshot.json --corpus qualification/staged/layout-visit-corpus.json --suite qualification/evidence/layout-prequalification/suite.json"
    exists: false
    owner: "OXY-Q001"
  - name: "other"
    label: "Validate the synthetic layout suite against its v7 lock fixture"
    command: "cargo +1.98.0 run -p xtask -- layout-prequalification validate --lock qualification/fixtures/layout-prequalification/valid/lock-snapshot.json --corpus qualification/fixtures/layout-prequalification/valid/corpus.json --suite-schema qualification/data-models/layout-prequalification-suite.schema.json --suite qualification/fixtures/layout-prequalification/valid/suite.json --output qualification/evidence/layout-prequalification/synthetic/suite-result.json"
    exists: false
    owner: "OXY-J010"
  - name: "other"
    label: "Validate the captured Wayland layout suite against its archived lock"
    command: "cargo +1.98.0 run -p xtask -- layout-prequalification validate --lock qualification/evidence/layout-prequalification/lock-snapshot.json --corpus qualification/staged/layout-visit-corpus.json --suite-schema qualification/data-models/layout-prequalification-suite.schema.json --suite qualification/evidence/layout-prequalification/suite.json --output qualification/evidence/layout-prequalification/suite-result.json"
    exists: false
    owner: "OXY-J010"
  - name: "build"
    label: "Verify the integrated Flutter patch series source"
    command: "zsh native/engine-bridge/flutter-engine/verify.zsh source"
    exists: false
    owner: "OXY-AE001"
  - name: "build"
    label: "Build and exercise the Dart-free Flutter engine"
    command: "zsh native/engine-bridge/flutter-engine/verify.zsh engine"
    exists: false
    owner: "OXY-AE002"
  - name: "build"
    label: "Build the locked integrated candidate with Dart disabled"
    command: "cargo +1.98.0 run -p xtask -- candidate build --candidate integrated --locked --dart-disabled"
    exists: false
    owner: "OXY-Z003"
  - name: "probe"
    label: "Present one frame through the Wayland integrated adapter"
    command: "cargo +1.98.0 run -p xtask -- probe --candidate integrated --environment wayland --smoke present-frame"
    exists: false
    owner: "OXY-AA004"
  - name: "test"
    label: "Verify surfaceless output without interactive display services"
    command: "cargo +1.98.0 test -p oxyflut-substrate-engine --all-features --test surfaceless -- --exact renders_without_display_services"
    exists: false
    owner: "OXY-AA005"
  - name: "docs"
    label: "Archived Markdown check for the recorded revisions"
    command: "prettier --prose-wrap never --check '.constitution/**/*.md'"
    exists: true
  - name: "test"
    label: "Repeat the archived schema and hashing checks"
    command: "cargo +1.98.0 test --workspace --all-features schema && cargo +1.98.0 test --workspace --all-features hash"
    exists: true
  - name: "test"
    label: "Repeat the archived traceability contract checks"
    command: "cargo +1.98.0 test -p xtask contracts::traceability"
    exists: true
  - name: "test"
    label: "Repeat the archived readiness contract checks"
    command: "cargo +1.98.0 test -p xtask contracts::readiness"
    exists: true
  - name: "test"
    label: "Repeat the archived native layout contract checks"
    command: "cargo +1.98.0 test -p xtask contracts::native"
    exists: true
  - name: "test"
    label: "Repeat the archived baseline fixture and CLI checks"
    command: "cargo +1.98.0 run -p xtask -- baseline validate --input qualification/fixtures/baselines/complete.synthetic.json && cargo +1.98.0 test -p xtask baseline"
    exists: true
  - name: "test"
    label: "Repeat the archived measurement fixture and CLI checks"
    command: "cargo +1.98.0 run -p xtask -- measurement validate --input qualification/fixtures/measurements/complete.synthetic.json && cargo +1.98.0 run -p xtask -- measurement validate --input qualification/fixtures/sample-validity/complete.synthetic.json && cargo +1.98.0 test -p xtask measurement"
    exists: true
layout:
  - path: ".constitution"
    purpose: "Product requirements, architecture, technical decisions, execution records, and sidecars for code-owned artifacts"
    exists: true
  - path: ".github/workflows"
    purpose: "Hosted contract-validation workflow"
    exists: true
  - path: ".envrc"
    purpose: "Optional direnv entry into the project devenv shell"
    exists: true
  - path: "Cargo.toml"
    purpose: "Workspace packages, exact direct dependency requirements, and shared Rust lint policy"
    exists: true
  - path: "Cargo.lock"
    purpose: "Resolved Rust workspace package graph"
    exists: true
  - path: "devenv.nix"
    purpose: "Project tools and verification entry points"
    exists: true
  - path: "devenv.yaml"
    purpose: "Reproducible shell inputs"
    exists: true
  - path: "devenv.lock"
    purpose: "Pinned development environment inputs"
    exists: true
  - path: "rust-toolchain.toml"
    purpose: "Host rustup toolchain and component pins"
    exists: true
  - path: "deny.toml"
    purpose: "Dependency source, license, and duplicate policy"
    exists: true
  - path: "crates/oxyflut"
    purpose: "Reviewed safe Rust application-facing exports"
    exists: true
  - path: "crates/oxyflut-runtime"
    purpose: "Runtime, owner generations, reactive state, and component lifecycle"
    exists: true
  - path: "crates/oxyflut-layout"
    purpose: "Box layout, custom layout, and null-substrate layout instrumentation"
    exists: true
  - path: "crates/oxyflut-scene"
    purpose: "Immutable scenes, damage, compositing, and reusable drawing"
    exists: true
  - path: "crates/oxyflut-assets"
    purpose: "Bounded asset loading, image decoding, and generation-scoped resources"
    exists: true
  - path: "crates/oxyflut-view"
    purpose: "Independent view state, scheduling, metrics, and recovery policy"
    exists: true
  - path: "crates/oxyflut-input"
    purpose: "Input routing, gesture arbitration, and focus"
    exists: true
  - path: "crates/oxyflut-text"
    purpose: "Shared editing, text indices, geometry, and input-method transactions"
    exists: true
  - path: "crates/oxyflut-semantics"
    purpose: "Semantics trees and reverse accessibility actions"
    exists: true
  - path: "crates/oxyflut-platform"
    purpose: "Normalized host lifecycle, callback intake, and operating-system services"
    exists: true
  - path: "crates/oxyflut-diagnostics"
    purpose: "Bounded, privacy-classified machine-local diagnostics"
    exists: true
  - path: "crates/oxyflut-qualification"
    purpose: "Qualification lock inputs, evidence, and validation library"
    exists: true
  - path: "crates/oxyflut-substrate"
    purpose: "Candidate-neutral substrate contract and test implementations"
    exists: true
  - path: "crates/oxyflut-substrate-engine"
    purpose: "Integrated-candidate adapter"
    exists: true
  - path: "crates/oxyflut-substrate-impeller"
    purpose: "Conditional focused-candidate adapter"
    exists: true
  - path: "native/engine-bridge"
    purpose: "Integrated native bridge and ABI projection"
    exists: true
  - path: "native/engine-bridge/flutter-engine"
    purpose: "Pinned Flutter patch series, source preparation, and Dart-free engine verification"
    exists: false
  - path: "platform/linux"
    purpose: "Wayland and X11 reference integration and support"
    exists: true
  - path: "platform/macos"
    purpose: "macOS reference integration and support"
    exists: true
  - path: "platform/windows"
    purpose: "Windows reference integration and support"
    exists: true
  - path: "qualification/contracts"
    purpose: "Authoritative Rust, C, and JSON qualification contracts and active lock material"
    exists: true
  - path: "qualification/data-models"
    purpose: "Owned JSON Schema contracts and schema reference"
    exists: true
  - path: "qualification/evidence"
    purpose: "Published qualification outputs and immutable digest-bound evidence"
    exists: false
  - path: "qualification/fixtures"
    purpose: "Frozen positive, negative, and migration fixture inputs"
    exists: true
  - path: "qualification/golden"
    purpose: "Golden rendering and native test expectations"
    exists: true
  - path: "qualification/probes"
    purpose: "Candidate and host integration probes"
    exists: true
  - path: "qualification/schemas"
    purpose: "External specification snapshots and validation-support schemas"
    exists: true
  - path: "qualification/staged"
    purpose: "Schema-defined inputs awaiting lock admission"
    exists: false
  - path: "qualification/tools"
    purpose: "Staged native toolchain and SDK utility identities"
    exists: true
  - path: "fuzz"
    purpose: "Campaign targets and corpus instructions"
    exists: true
  - path: "xtask"
    purpose: "Repository qualification command interface and contract enforcement"
    exists: true
live_verification: []
commit_convention: "Use Conventional Commits. Explain the compatibility effect in the commit body when changing a public contract, ABI, schema, qualification meter, or frozen dependency."
---

# Qualification implementation guidelines

## Qualification scope

Phase 3A governs qualification infrastructure, common contract checks, candidate probes, evidence collection, and shared-runtime implementation. The machine-readable phase authority is `qualification/contracts/specification-phase.json`. It uses schema version `2.0.0`, retains product `specificationVersion: "0.15.0"`, and sets `productionReady` to `false`. The structured technical specification uses its own documentation version in [the technical changelog](changelog.yaml).

Stage 4 can plan the substrate-neutral crates `oxyflut-runtime`, `oxyflut-layout`, `oxyflut-scene`, `oxyflut-text`, `oxyflut-semantics`, `oxyflut-input`, `oxyflut-platform`, `oxyflut-view`, and `oxyflut-diagnostics`, plus the candidate-neutral `oxyflut-substrate` contract crate, with a null or test substrate. Work against `qualification/contracts/oxyflut-public.rs` and `qualification/contracts/oxyflut-substrate.rs`. The product phase record authorizes this scope and the reviewed facade without an environment readiness flag. The source-admission test still checks the gated adapters, engine bridge, and host directories against their qualification authority. Migrate that test with the v7 readiness reader in OXY-E011.

Qualify Wayland, X11, macOS, and Windows in that order. Each environment's `candidateImplementationReady` gates its candidate adapter and engine bridge work. A pre-implementation known unknown (KU) can justify an unscored, nonproduction probe using the frozen evidence contract. Such a probe cannot emit comparative scores or select a candidate. Each environment's `measurementReady` gates comparable or scored measurements after completed candidate source identities are pinned. A changed pre-implementation input resets the affected environment's readiness. A changed completed source pin after measurements start requires a new lock lineage and reruns for affected evidence. [Environment-sequenced qualification readiness](adrs/ADR-0011-environment-sequenced-readiness.md)

Qualify the integrated candidate first. Build and qualify the focused candidate only if the integrated candidate fails hard-gate eligibility on Wayland. Require `measurementPolicy.scoringAnchors` and `measurementPolicy.assessors` at the measurement gate when two candidates enter. Use the same frozen suite for every entrant. A complete first-environment result can support a provisional selection and next-environment adapter work. Preserve the untriggered candidate's build recipe through final selection.

## Code and artifact layout

Use the path and ownership records in this document when adding code or artifacts. Create packages and build tooling through their supported command-line interfaces. The `oxyflut` crate reexports the reviewed safe Rust surface. Internal crates implement the logical boundaries. Candidate adapter crates implement the same substrate interface and keep raw native handles private. [Logical domain boundaries](../architecture/boundaries.yaml)

Author Rust, C, and JSON contracts in `qualification/contracts/`. Keep their owned JSON Schema definitions in `qualification/data-models/` and externally sourced schemas and validation-support schemas in `qualification/schemas/`. Match each artifact to its technical-specification sidecar. The qualification-schema and fixture landing that defines an input owns its staged copy under `qualification/staged/`. The command that produces an evidence record owns publishing its schema-valid, digest-bound files under `qualification/evidence/`.

Phase 3A keeps application state in memory. Oxyflut owns durable qualification evidence, diagnostic files, manifests, ingress inventories, capability traceability, and specification-phase state. Use the owned schemas to keep those formats versioned and portable. Phase 3A excludes a database, network service, remote telemetry, an application plugin runtime, and a custom shader API.

## Development and delivery

The project uses owner-led development with pull requests into `master`. The owner reviews the implementation after local corrections and rebases the pull request onto `master` for integration. Retest checks affected by a rebase before relying on their results. The project has no published process for accepting outside contributions. Treat the committed pull-request workflow as an existing project gate. [Qualification foundation closeout](../tasks/completed/EPIC-A-qualification-foundation.yaml) · [Hosted workflow](../../.github/workflows/contracts.yml)

Enter the locked environment with `devenv shell` or the repository's `direnv` entry. Run the declared verification commands there. Rust comes from the host rustup installation, with the workspace pin and components defined in `rust-toolchain.toml`. The pinned shell supplies the native toolchain, formatters, and dependency tools. The hosted contract job runs on pull requests and pushes to `master`. It uses a read-only checkout credential policy and the same six script entry points as local verification. Release signing, packaging, and publication belong to Phase 3B and require their own release execution. [Local shell scripts](../../devenv.nix) · [Hosted workflow](../../.github/workflows/contracts.yml)

Use `contracts-validate`, `fmt-check`, `clippy-check`, `test-all`, `docs-check`, and `deny-check` for the local and hosted gates. `docs-check` checks formatting for repository Markdown. It excludes the digest-pinned fixtures and the critical path generated by the constitution renderer. `deny-check` checks licenses, bans, and sources.

Use `type/description` branch names and Conventional Commits. Explain the compatibility effect in the body of commits that change a public contract, ABI, schema, qualification meter, or frozen dependency. Prefer public-interface tests and existing coverage that supplies acceptance evidence. Add isolated tests when they provide a decisive check for a contract invariant or regression.

## Offline RustSec advisory verification

Advisory validation is blocked until Stage 3 binds a pinned offline RustSec advisory database and refresh policy. OD-02 tracks the project owner's approval of the database source and snapshot digest, refresh authority, and refresh cadence. Bind those inputs and the offline database location used in continuous integration before adding `cargo +1.98.0 deny check advisories` to the verification contract.

OXY-AB016 can complete its migration notes and input ownership records while the advisory decision stays open. The shell provides `cargo-audit`. Tool availability does not satisfy the advisory gate. Advisory execution remains blocked when a required input is absent, unverified, or does not match the approved digest.

## Rust standards

- Use Rust 1.98.0, edition 2024, Cargo resolver version 3, and one committed workspace lockfile.
- Deny warnings in workspace continuous integration. Document the public interface and follow the published Rust API Guidelines.
- Keep helpers private by default. Use `pub(crate)` for intentional internal sharing.
- Use strong types for identifiers, lengths, indices, durations, and owner generations. Check conversions.
- Use `Result` for expected failure and `Option` for absence. Reject invalid boundary input with structured errors.
- Avoid sentinel values, panics, `unwrap`, `expect`, unchecked numeric casts, and wildcard enum matches in production library paths.
- Put each `unsafe` operation in the smallest possible function. In its `SAFETY` comment, name the relevant lifetime, aliasing, thread, nullability, and layout invariants. Use names, types, and structure for ordinary implementation details.
- Keep callback intake and mutable application or view state on separate logical executors even when they share an operating-system thread. Drain intake at nonreentrant checkpoints. Use bounded message passing for worker and graphics-affine crossings.
- Release locks before invoking application code, candidate or platform callbacks, or diagnostic sinks.
- Keep measured steady-state paint traversal free from global heap allocation.

Use local workspace paths for sibling crates and exact approved crates.io requirements for external direct dependencies. OXY-AD001 resolves the facade links and the approved shared-runtime dependencies. OXY-Q001, OXY-Z003, and OXY-AA004 own later Cargo.lock changes needed by their example, bridge, and smoke harness. The dependency order serializes those lockfile writes.

The workspace's intended direct-use `smallvec` pin is `=1.15.1` with default features disabled. At the alignment baseline, `Cargo.lock` resolves `1.15.2` only through the transitive graph. Verify the exact direct-use version when a workspace member first selects it.

## Native boundaries and candidate builds

- Use `qualification/contracts/oxyflut-substrate.rs` for the candidate-neutral Rust contract. The focused adapter calls generated standalone SDK bindings. The integrated adapter calls the `OxySubstrateApi` table.
- Generate focused bindings from the pinned `impeller.h` file with `bindgen` 0.72.1. Commit the generated hash and check its layout with the C compiler.
- Use `qualification/contracts/oxyflut-substrate.h` as the integrated-candidate C ABI authority. Generate the Rust `sys` projection with `bindgen` 0.72.1. Lock the generated hash and fail on layout, symbol, calling-convention, or nullability drift. Use `cbindgen` for tests that compare Rust layout mirrors.
- Put `struct_size` and `abi_version` first in every extensible structure. Use fixed-width integers. Keep C or C++ `bool`, `size_t`, exceptions, templates, standard-library types, and Rust layout outside the ABI.
- Treat pointers as borrowed except where a named retain or release operation transfers ownership. Copy callback-scoped data before returning if the receiver needs to retain it.
- Catch Rust panics and C++ exceptions before they cross the C ABI. Reject callbacks after the owner's generation starts teardown.
- Acquire the integrated API through `OxySubstrateGetApi` and verify the negotiated ABI prefix before calling a function in the table.
- Treat mutable application owner objects as `!Send + !Sync`. Copyable generation identifiers are `Send + Sync` and grant no object access. Immutable scenes and decoded data can be `Send + Sync`. Keep native views and graphics handles executor-affine unless the selected candidate proves a narrower transfer rule.

Pin Flutter framework 3.47.0 at `4cf24164269a5ebf0c16a028a00727d0e77bbb05` and engine revision `5f77625673248ee5846fbcaf5d3e1a3878386fd7`. Use the framework's `bin/internal/engine.version` and dependency lock to resolve Clang, GN, Ninja, sysroot, and engine dependencies. Record all resolved tool digests and generated build configuration in the qualification lock. Reject unrecorded substitutions. Rehearse both upgrade transitions across Flutter 3.41.0, 3.44.0, and 3.47.0. Retain the results under research or spikes. [Pinned framework engine revision](https://github.com/flutter/flutter/blob/4cf24164269a5ebf0c16a028a00727d0e77bbb05/bin/internal/engine.version)

Maintain the Flutter patch series and source manifest under `native/engine-bridge/flutter-engine/`. Replay the series against the pinned engine parent and verify the resulting Git tree and commit before building. The engine verification command checks the pinned Linux x64 build and the headless controller path. The candidate build reuses the source preparation command and audits its own linked artifact. [Integrated Flutter patch series](adrs/ADR-0012-integrated-flutter-patch-series.md)

Rust owns the application runtime. The retained Flutter engine uses a language-neutral runtime controller and supports only `flutter_enable_dart=false` for maintained builds. Use stock Flutter for diagnostic comparisons that require Dart. For every scored, measured, packaged, or distributed variant, verify the actual link inputs and inspect the resulting binary for Dart runtime imports, symbols, and strings. Normalize inherited platform and timing callbacks through the integrated C contract before applying product state changes. [Dart-free engine proof](../spikes/SPK-OXY-OD005.md)

Use standalone SDK artifacts from the pinned engine revision for the conditional focused adapter. Pin the `impeller.h` Git blob `440f83aac6580495e488ba350e6d5cbbb32e2f11` and record the `darwin-arm64`, `linux-x64`, and `windows-x64` artifact hashes and sizes in the qualification lock. Rust owns the focused platform integration, view coordination, asset decoding, and recovery policy. Use the same public and substrate Rust contracts, evidence schemas, and capability corpus for every entrant. [Standalone SDK interface](https://github.com/flutter/flutter/tree/4cf24164269a5ebf0c16a028a00727d0e77bbb05/engine/src/flutter/impeller/toolkit/interop)

## Platform qualification pins

The following rows define the Tier 1 reference configurations. Record hardware, driver, installed shared-library, and SDK artifact identities in the qualification lock before measurement.

| Environment | Reference configuration and open floor | Focused candidate host | Integrated candidate host |
| --- | --- | --- | --- |
| macOS | arm64 macOS 26.5 SDK through Xcode 26.6 build `17F113`. The minimum deployment target remains a gating KU. | `objc2` with AppKit and Core Graphics. Integrate accessibility, text input, clipboard, and view-associated display links directly. | Use the Flutter macOS embedder from the pinned fork and normalize callbacks through the adapter. Use the same external display observer. |
| Windows | x86-64 Windows 11 25H2, Visual Studio Build Tools 2022 17.14.39, and Windows SDK 10.0.26100.8876. The minimum supported build remains a gating KU. | `windows` with explicit Win32, text, accessibility, clipboard, per-output DXGI observation, and graphics features. | Use the Flutter Windows embedder from the pinned fork and normalize callbacks through the adapter. Use the same external per-output observer. |
| Wayland | `thinkpadp14s`, x86_64 NixOS 26.11, AMD Renoir integrated GPU, Hyprland Wayland session. Freeze the compositor, protocol, and interface version set from validated capture. | `gtk4` with `v4_20`, `glib`, `wayland-client`, and `wayland-protocols`. | Use the Flutter Linux embedder from the pinned fork. Supplement only where a P0 probe shows an inherited gap. An independent opportunity source remains a gating KU for every entrant. |
| X11 | The same `thinkpadp14s` NixOS configuration. Require a Wayland session, a matching `DISPLAY` and Xwayland process, and a response from `xdpyinfo`. Require a responsive Xvfb server on its own display. Freeze the Xwayland, Xvfb, and X protocol versions from validated captures. | The same GTK and GLib pins plus `x11rb` for independent display and window-system evidence. | Use the Flutter Linux embedder from the pinned fork. Supplement only where a P0 probe shows an inherited gap. An independent opportunity source remains a gating KU for every entrant. |

The two Linux paths share the Hyprland/Xwayland host configuration, a documented qualification risk. NixOS supersedes the earlier Ubuntu 26.04 LTS qualification reference. Phase 3B must remove unused host dependencies and repeat artifact, memory, license, and security checks. [Platform hosts](adrs/ADR-0005-platform-hosts.md)

### Linux reference identity and lock semantics

Linux `hardwareId` is the nonserial DMI product name the collector reads from `/sys/class/dmi/id/product_name` or `/sys/devices/virtual/dmi/id/product_name`. The collector validates the hostname `thinkpadp14s` separately, normalizes the GPU family as `amd-renoir-integrated-gpu`, and requires Hyprland. The active lock leaves both Linux `hardwareId` values null pending complete capture.

Linux `systemPackageLockDigest` binds the SHA-256 digest of the `narHash` from `nix path-info --json /run/current-system`. This identifies the evaluated NixOS closure. The active lock leaves the field null because the preserved discovery probe lacks the closure output. Capture it before admitting the environment. [Reference hardware access register](../research/reference-hardware-access.md)

Run the declared Wayland and X11 capture commands from the locked shell. Use the pinned `wayland-info` on the Wayland reference session and the pinned `xdpyinfo` on the identified Xwayland and separate Xvfb displays. Choose each display using the reference hardware procedure. Retain the projection, companion inventory, and complete stdout byte counts. The 256 KiB bound applies to each capture. A truncated protocol listing must report `inventory-exceeds-bound` and leave the corresponding floor open. [X11 access probe](../research/reference-hardware-access.md#x11-access-probe) · [Reference-environment minimum versions](adrs/ADR-0011-environment-sequenced-readiness.md#reference-environment-minimum-versions)

## Contract evolution and diagnostics

- Add optional schema fields with a minor version only after old readers pass fixtures for the updated document. Removing a field, changing its meaning, narrowing a valid range, or changing an identifier requires a major version and an explicit migration.
- Preserve raw evidence in its original version and keep its source digest. A migration publishes a distinct derived record. Recompute affected derived parents, sidecars, and active lock references in dependency order.
- Advance the C ABI version for layout, calling-convention, ownership, lifetime, or semantic changes. Advance the public crate major version for application-facing breaking changes after v1.0.0.
- Construct diagnostic files using `qualification/data-models/diagnostic-event.schema.json` and the versioned diagnostic event registry. Keep emission one-way, nonblocking, bounded, and content-free for private fields.
- Exclude clipboard contents, entered text, input method editor text, accessibility strings, user-selected paths, and platform-message bodies from diagnostic records. Omit exporters from Phase 3A production-shaped measurement variants.

## Verification and interface coverage

Run `contracts validate` to check local schemas and instances, upstream sets, digests, Rust contracts, the authoritative C header and generated bindings, baselines, score arithmetic, selection, and promotion. Run `evidence verify PATH` to check the declared media type, schema, canonical derived form, and digests without rewriting original bytes. Run `external-contracts verify` for staged SPDX, in-toto, SLSA, and DSSE inputs using local snapshots only. For `evidence verify`, `baseline validate`, and `measurement validate`, replace `PATH` with the repository-relative artifact path.

OXY-M007 publishes the approved 52-capability baseline under schema v5 with the declared publication command. The approved source is `qualification/fixtures/baselines/approved-capability-baseline.json`. Pass the output directory `qualification/evidence/baselines`. The publisher writes `<sha256>.json` and `<sha256>.provenance.json` there, using the canonical baseline digest in both filenames. Qualification artifacts retain published capability keys. The PRD capability records map those keys to the structured capability IDs through `legacy_id`. Record project-owner approval in the baseline provenance before admission. `measurement validate` checks a raw-measurement or sample-validity record. To test one shared-runtime crate, replace `CRATE` in the per-crate command with its workspace package name. [Capability baseline approval](adrs/ADR-0011-environment-sequenced-readiness.md#capability-baseline-approval)

Supply `wayland`, `x11`, `macos`, or `windows` for `ENVIRONMENT`. Give `environment inspect` a repository-relative output under `qualification/evidence/`. It writes a projection and a content-bounded companion inventory. Fixture tests prove CLI validation and publication behavior. They do not establish a reference system's closure or protocol floors. Those require live captures on the authorized reference hardware. macOS and Windows remain blocked on accountable reference hosts. The staged toolchain evidence covers only `x86_64-unknown-linux-gnu`.

OXY-J010 validates its checked-in synthetic suite and writes a result under `qualification/evidence/layout-prequalification/synthetic/`. OXY-Q001 runs the declared generator and live validator against its archived `lock-snapshot.json` and the staged corpus. The live suite and result belong under `qualification/evidence/layout-prequalification/`. Use the Wayland reference session and the shared layout crate with a null substrate. The validator enforces six complete fixture tuples, the archived lock and source identities, and the exact counters and timing calculation. [Layout-cap prequalification](adrs/ADR-0011-environment-sequenced-readiness.md#layout-cap-prequalification)

Qualification commands write content-free diagnostics to standard error. Validation, evidence, inspection, build, probe, and qualification exit 0 on success and 1 on invalid input or failure. Lock status returns 0 for ready, 2 for valid but open, and 1 for invalid. Active lock v6 still has one global gate per status type. Planned lock v7 supports one environment at a time. When `--environment` is omitted under v7, report all environments and exit 2 if any gate remains open.

The planned present-frame smoke command exercises the integrated adapter against the actual Wayland host. It creates the runtime and view, submits one scene, and exits after exactly one normalized presentation acknowledgement. Timing is diagnostic only. The planned surfaceless check exercises the integrated adapter through a bridge that detects window, interactive display, drawable, swapchain, and presentation activity. The direct checks cover those two interfaces. Full SDK behavior, release measurements, accessibility transport, independent presentation opportunity, and platform recovery require the frozen interface suite on each entered environment.

The focused build command `candidate build --candidate focused --locked`, the full matrix `probe --candidate CANDIDATE --environment ENVIRONMENT`, `qualify --all-candidates --locked`, and `cargo +1.98.0 fuzz run FUZZ_TARGET` are deferred interfaces. The tool shells and CLI placeholders do not implement those workflows. Plan their producers after the relevant qualification prerequisites. The focused build remains conditional on the Wayland failure trigger. Use frozen entrant identifiers, environment identifiers, and ingress targets when these interfaces land.

## Scheduled qualification landings

The check groups retain the requirement identifiers from the readiness reconciliation. The research report records the original file paths and versions from its review. Use the native paths and current schemas here for implementation. [Readiness reconciliation](../research/pre-implementation-readiness.md)

| Check group | Required landings and evidence |
| --- | --- |
| T1.1–T1.3 and T1.7 | Complete the routed traceability, specification-phase, and raw-measurement schema revisions. Traceability v4 and the Phase 3A scope update already have their own schema identities. Add semantic-role registry and snapshot schemas. Migrate accessibility maps from v5 to v6. Migrate qualification evidence and selection decisions for environment eligibility, immutable snapshots, candidate states, and provisional or final selection. Check discovery, physical contract-test resolution, `ACCESSIBILITY_MAP_SCHEMA`, and promotion. |
| T1.4, T1.4a, and T1.6 | After OXY-E001 and OXY-E002, OXY-E011 migrates the global lock from v6 to per-environment v7. Land the schema, active lock, readers, typed inventory and version floors, migration pair, fixtures, and affected digests together. Leave readiness flags false, the five layout digests unset, and missing inputs open. Enforce the environment attribution and the conditional two-entrant measurement requirements with `LOCK_SCHEMA`, `candidate_input_issues`, `POLICY_FIELDS`, `KNOWN_UNKNOWN_BINDINGS`, and lock-status exact sets. |
| T1.5, T1.5a, T1.8, and T2.3 | OXY-J010 lands the layout record, run, and suite schemas and corpora after OXY-E011. Enforce the six-tuple matrix, `paintSubmissionNs: null`, and timing arithmetic. OXY-O026 lands the workload-input schema and corpus after the layout schemas and OXY-I012's seventh committed instance. Check schema counts 23 then 24 and run the fixture corpus. |
| T2.1–T2.2 and T2.4–T2.5 | Land semantic-role and accessibility-map corpora, the accessibility-map v5-to-v6 migration pair, and the qualification-lock v6-to-v7 migration pair and readiness corpora. In OXY-I009, migrate the active accessibility reader, generated lock maps, and negative traceability fixtures together. Use OXY-E003's registry and snapshot fixtures for digest-bound test referents until OXY-I012 publishes the authoritative artifacts. Classify the layout-prequalification corpus in the schema registry. Check instance discovery, `LOCK_SCHEMA`, `run_fixture_corpus`, and `validate_migration_fixture`. |
| T2.6 and T2.7 | Preserve and verify sidecar-backed macOS, Wayland, and X11 external excerpts offline. Keep the Windows excerpt exemption pending capture on the Windows reference host. Add positive and negative provisional-selection corpora under qualification evidence and selection decision. |
| T3.1–T3.2 and T7.1 | Publish the generated semantic-role registry with its digest. Update Rust and C role definitions, registry pointers, traceability and physical contract-test bindings, and platform baseline evidence after external fixture preservation. Check schema discovery, `validate_required_symbol_edges`, generated role consistency, and `validate_platform_baseline`. |
| T3.3–T3.3b | Add typed lock policy references, path-bound layout digests, pathless layout identities, and known-unknown checks. Preserve source-required nulls. Verify `candidate_implementation_report`, `StagedInputRegistry::candidate_status_input_bindings`, `collect_measurement_policy`, `collect_known_unknowns`, and the readiness family in `validate_workspace`. |
| T3.3c and T7.2 | OXY-L006 publishes and validates the typed Wayland projection, companion inventory, tool identities, system-closure proof, and 256 KiB bound. OXY-N015 admits the validated Wayland pair and freezes that floor with the other staged lock inputs. OXY-R027 captures and binds the X11 projection in its later readiness wave. Enforce `validate_lock_environment_projection` and check complete and truncated captures. |
| T3.3d–T3.3f | OXY-N015 owns the public per-environment lock-status versions and exact exit codes. Admit the validated Wayland capture, approved v5 baseline, security inputs, and layout inputs together. Recompute affected active and derived digests. Report staged layout digests and identities. Preserve resolved-tool classification and check `verify_lock_resolved_tools_classified`. OXY-N023 owns the selection and promotion checks for candidate states, assessor conditions, and ordered snapshots. |
| T3.4, T3.4a, and T3.4d | Land the layout counter and probe contracts in the public and qualification Rust surfaces and platform ADR. Add the external-client contract assertion. Keep the schema inventory in `.constitution/tech-spec/data-models/README.md` current as schemas land. Check the `rust-contract` family and `contracts validate`. |
| T3.4b | OXY-J010 registers the public `layout-prequalification validate` command and runs it against a synthetic suite with a snapshot valid under committed lock v7. Exercise the command and custom-validator fixture corpus. |
| T3.5 | Land the accessibility-map and lock migration notes and the split between Stage 3 schema and typing ownership and Stage 4 workload and scoring-anchor production. Preserve the offline advisory block while OD-02 is unresolved. Exercise `baseline validate`, `measurement validate`, `generate_templates`, and `digests::validate_workspace`. |
| T4.1–T5.2 | Update active known-unknown arrays in one sorted transaction. Carry the B005 and B006 binding changes into readiness fixtures and preserve the exact open and cleared sets. Check `committed_candidate_gate_is_valid_but_open_with_the_exact_ku_set`, `clearing_a_ku_string_without_its_evidence_keeps_the_gate_open`, and the lock-status mutation assertions. |
| T5.3–T5.6 | Update instance and schema counters as landings occur. Verify ABI 7 through 10 reject before callbacks install once ABI 11 lands. Add exact accessibility registry edges and validate required accessibility categories. Generalize named migration-pair validation and use `validate_migration_fixture` for its corpus. |
| T6.1–T6.3 | Run the scheduled active product-version migration separately from the documentation version, with regenerated digests and active-specification equality. Recount affected literals in code and qualification artifacts and verify `validate_workspace`. Record the release in the technical changelog after `digests::validate_workspace`. |
| T8.1–T8.4 | Land ABI 11, then regenerate native layout, bindings, and digest sidecars. OXY-K021 stages and validates the frozen fuzz corpora and security-patch rehearsal. OXY-K022 publishes and validates the frozen layout corpus and counting rules and the three schema digests after OXY-E011 and OXY-J010. OXY-N015 binds those independently published inputs in one active-lock write. Verify ABI layouts, bindings, policy fields, and the layout validator. |
| T8.5–T8.6 | After the evidence migration and active lock writes, re-freeze affected selection and qualification evidence, sidecars, derived parents, and lock references. Verify the ADR-0010 citation and production-readiness fixtures. Preserve immutable snapshot bytes and check the ordered lineage. Keep final selection and promotion pending real qualification evidence. |

## Production promotion

Stage 4 must validate the phase record before planning. While `productionReady` is false, keep production delivery and removal of a candidate outside the plan. Only a completed Phase 3B can authorize production work. Satisfy every promotion requirement in ADR-0001 and ADR-0010.

- Reach `candidateImplementationReady: true` for each environment before its candidate-adapter or engine-bridge work. Reach `measurementReady: true` and pin completed candidate sources before collecting comparable evidence. Bind each result to its immutable, measurement-ready snapshot in the verified lineage.
- Apply CAP-049 through CAP-052 to preserved evidence. Make a final eligible selection after Wayland, X11, macOS, and Windows all pass. Freeze and pass the common-case layout visit cap across its qualification corpus.
- Accept ADR-0010 with the selected candidate and verified citations. Remove the losing candidate from the production workspace, dependency graph, artifacts, and verification commands.
- Give every remaining bill-of-materials entry an Adopt, Trial, or Hold posture for production and a verified source hash. Freeze public Rust, native ABI, platform contracts, migrations, and the supported target matrix for the selected candidate.
- Verify every P0 capability and applicable product constraint in the selected production configuration on all Tier 1 environments.
- Advance `qualification/contracts/specification-phase.json` to `production-3b`, set `productionReady` to true, and permit production Stage 4 planning. Set the product `specificationVersion` to `1.0.0` or later. Release Stage 3 v1.0.0 or later and record the promotion in [the technical changelog](changelog.yaml).
