# Spike report: OXY-F001 Dart-free integrated-candidate build

## Effort

- **Budget:** 3 points.
- **Status:** Complete.
- **Budget clock start:** 2026-12-01T09:15:10Z.
- **Evidence cutoff:** 2026-12-01T09:38:38Z, 23 minutes 28 seconds after the budget-clock start.
- **Hard budget boundary:** 30-40 minutes for checkout, GN generation, and Ninja work. The spike stopped inside that boundary; no deadline extension was used.

## Question

- **Decision this spike must produce:** Does Flutter framework commit `4cf24164269a5ebf0c16a028a00727d0e77bbb05`, with its pinned engine revision `5f77625673248ee5846fbcaf5d3e1a3878386fd7`, build for `linux-x64` with `flutter_enable_dart=false` without patches, and which source subsystems must the bridge retain while the runtime controller replaces the application runtime?
- **Short answer:** No. At the pinned revision, `flutter_enable_dart` is not a declared or referenced GN argument anywhere in the inspected build source. Supplying `flutter_enable_dart=false` is therefore not a Dart-disable mechanism. The integrated embedder target also statically and unconditionally incorporates the Dart runtime through the production build graph. The pinned unpatched source cannot produce a Dart-free integrated candidate under the required flag.
- **Chosen option:** **Option C — the pinned source does not build Dart-free.** Record the failing configuration and preserve the focused-candidate trigger without weakening the frozen suite.

## Context and objective

- **Triggering upstream file or section:** [Native boundaries and candidate builds](../tech-spec/guidelines.md#native-boundaries-and-candidate-builds).
- **Governing requirement:** `guidelines.md:366-370` pins Flutter framework `4cf24164269a5ebf0c16a028a00727d0e77bbb05` and engine revision `5f77625673248ee5846fbcaf5d3e1a3878386fd7`; `guidelines.md:368` says the integrated fork replaces the application runtime using a language-neutral runtime controller and that every scored, measured, packaged, or distributed variant must set `flutter_enable_dart=false` and pass binary inspection.
- **Target surface:** Linux integrated-candidate build boundary, linked-subsystem inventory, GN arguments, binary size, build duration, and application-runtime replacement inventory.
- **Archetype / surface:** Library/SDK with a System/Native rendering-substrate boundary.
- **Implementation exclusion:** This spike did not implement `candidate build`, patch Flutter, edit a technical specification, or change any file other than this report.

## Decision criteria

The spike would select Option A only if the unpatched pinned source both accepted `flutter_enable_dart=false` as an effective build control and produced a Linux x64 integrated artifact whose inspection showed no forbidden Dart runtime imports or strings. It would select Option B only if a specific, bounded source patch were proven sufficient. It selects Option C when the pinned source has no effective Dart-disable build boundary or when the production integrated graph necessarily links Dart. An unresolved result was available only if the effort budget expired before enough evidence existed.

The source evidence is sufficient even though the local dependency synchronization did not complete: a build argument that is absent from the pinned build source cannot remove the Dart runtime, and the pinned graph names the Dart runtime as a production dependency of the integrated embedder. The incomplete local build is therefore a limitation on artifact measurement, not on the negative answer to the feasibility question.

## Verified identity and environment

Framework checkout identity, pinned engine revision, and depot-tools identity were verified directly:

```text
4cf24164269a5ebf0c16a028a00727d0e77bbb05
5f77625673248ee5846fbcaf5d3e1a3878386fd7
580b4ff3f5cd0dcaa2eacda28cefe0f45320e8f7
```

The first line is the framework `HEAD`; the second is the exact content of `bin/internal/engine.version`; the third is the pinned depot-tools revision from `DEPS:231-232`.

The pinned-revision relationship between these two commits was verified through the upstream comparison `5f77625673248ee5846fbcaf5d3e1a3878386fd7...4cf24164269a5ebf0c16a028a00727d0e77bbb05`: the framework commit `4cf24164269a5ebf0c16a028a00727d0e77bbb05` is the immediate child of the engine/source commit `5f77625673248ee5846fbcaf5d3e1a3878386fd7` (`ahead_by: 1`, `behind_by: 0`), and the single intervening commit changes only `bin/internal/engine.version`. This does not mean the inspection was performed at the engine/source commit: all inspection in this report was performed at framework commit `4cf24164269a5ebf0c16a028a00727d0e77bbb05`. What the comparison establishes is that the `engine/src/**` tree inspected at the framework commit is identical to the `engine/src/**` tree of the pinned engine/source revision `5f77625673248ee5846fbcaf5d3e1a3878386fd7` itself, because the only difference between the two revisions is the version file `bin/internal/engine.version`, which lies outside `engine/src/**`. Source and build-graph evidence under `engine/src/**` is therefore decisive for the pinned engine/source revision tree even though the checkout inspected was the framework commit.

Host and toolchain environment:

- Host: `thinkpadp14s`, x86_64 NixOS.
- Scratch root: `/tmp/oxyflut-spk-f001` only.
- `/tmp` is an 8 GiB tmpfs on this host. This constraint was decisive for dependency acquisition.
- Python execution used Nixpkgs commit `56c02bc00adcf003215cc4bd996d6efaf4cff188`, Python 3.12.14, with `httplib2`, `requests`, and `six`.
- The pinned depot-tools checkout was used for `gclient`, CIPD, and `vpython3` path resolution. `DEPOT_TOOLS_UPDATE=0` was set.
- No system or unpinned Flutter engine artifact was substituted.
- Ninja parallelism was never tested because GN did not produce `build.ninja`; the intended cap was `-j 4`.

Relevant dependency pins read directly from the pinned `DEPS` file:

- `dart_revision`: `da6595cd6bb5d4c0a185d759a025e879ff06e631` (`DEPS:59`).
- `skia_revision`: `8df24be66531469e576a806749a0202ae26b8d08` (`DEPS:19`).
- Clang version: `git_revision:80743bd43fd5b38fedc503308e7a652e23d3ec93` (`DEPS:43`).
- GN CIPD package: `gn/gn/${{platform}}` at `git_revision:81b24e01531ecf0eff12ec9359a555ec3944ec4e` (`DEPS:634-641`).
- Ninja CIPD package: `infra/3pp/tools/ninja/${{platform}}` at `version:2@1.11.1.chromium.4` (`DEPS:643-650`).
- Dart SDK source dependency: `engine/src/flutter/third_party/dart` from `sdk.git` at the pinned Dart revision (`DEPS:288-289`).
- Skia source dependency: `engine/src/flutter/third_party/skia` at the pinned Skia revision (`DEPS:474-475`).

## Commands run and preserved outcomes

### Framework and depot-tools acquisition

The framework was fetched into scratch with a blobless shallow partial clone and checked out detached at the pinned framework commit. Depot tools were shallow-fetched at the pinned depot-tools revision. The preserved restart transcript was:

```text
restart_fetch_start=2026-12-01T09:30:34Z
$ git init /tmp/oxyflut-spk-f001/flutter &&
  git remote add origin https://github.com/flutter/flutter.git &&
  git fetch --depth=1 --filter=blob:none origin 4cf24164269a5ebf0c16a028a00727d0e77bbb05 &&
  git checkout --detach FETCH_HEAD
HEAD is now at 4cf2416 [flutter-3.47-candidate.0] Sync engine.version to 5f77625673248ee5846fbcaf5d3e1a3878386fd7 (#190943)
$ git init/fetch/checkout pinned depot_tools 580b4ff3f5cd0dcaa2eacda28cefe0f45320e8f7
HEAD is now at 580b4ff Roll recipe dependencies (trivial).
$ pinned identities
4cf24164269a5ebf0c16a028a00727d0e77bbb05
5f77625673248ee5846fbcaf5d3e1a3878386fd7
580b4ff3f5cd0dcaa2eacda28cefe0f45320e8f7
restart_fetch_end=2026-12-01T09:30:48Z
```

The `.gclient` file used the standard `.` solution and disabled Android, Emscripten, esbuild, Fuchsia, JDK, Windows, githooks, and RBE downloads. Linux dependency download remained enabled. No dependency revision was changed.

### Dependency synchronization attempt

The corrected synchronization command was:

```text
$ cd /tmp/oxyflut-spk-f001/flutter &&
  nix shell --impure --expr <pinned python312 env: httplib2 requests six>
    -c /tmp/oxyflut-spk-f001/env.sh
    gclient sync --no-history --nohooks -j 4
    --output-json=/tmp/oxyflut-spk-f001/logs/gclient-sync.json
sync_start=2026-12-01T09:32:01Z
```

`--nohooks` was used to separate dependency acquisition from hook execution. Hooks therefore did not install the Linux sysroot or generate Dart package configuration files.

The first synchronization strategy, started at 09:26:53Z, mistakenly combined `--shallow` with a `GIT_CACHE_PATH`. Inspection of the pinned depot-tools implementation showed that `--shallow` populated mirror caches with depth 10000, duplicating large repositories outside the checkouts. That strategy was abandoned before treating it as evidence; the owned scratch directory was removed and recreated. This was an environment/procedure correction, not an upstream Flutter failure.

The corrected `--no-history` synchronization directly fetched shallow dependency checkouts, but the 8 GiB tmpfs filled during CIPD extraction. The first preserved no-space errors were in the pinned Clang package extraction:

```text
________ running 'cipd ensure -log-level error -root /tmp/oxyflut-spk-f001/flutter -ensure-file /tmp/oxyflut-spk-f001/tmp/tmp1fuqnz96.ensure' in '.'
[P3573960 06:33:26.638 client.go:2179 E] [unzip  1/10] Failed to install fuchsia/third_party/clang/linux-amd64 in "engine/src/flutter/buildtools/linux-x64/clang": err[0]: write /tmp/oxyflut-spk-f001/flutter/.cipd/pkgs/0/VVDENkAXPpKK/lib/clang/23/lib/x86_64-pc-windows-msvc/clang_rt.fuzzer.lib: no space left on device
err[1]: write /tmp/oxyflut-spk-f001/flutter/.cipd/pkgs/0/VVDENkAXPpKK/lib/aarch64-unknown-fuchsia/asan+noexcept/libc++.a: no space left on device
err[2]: write /tmp/oxyflut-spk-f001/flutter/.cipd/pkgs/0/VVDENkAXPpKK/lib/x86_64-pc-windows-msvc/libc++.lib: no space left on device
err[3]: write /tmp/oxyflut-spk-f001/flutter/.cipd/pkgs/0/VVDENkAXPpKK/bin/llvm-bolt-binary-analysis: no space left on device
```

At 2026-12-01T09:33:53Z the recorded disk state was `tmpfs 8.0G total, 0 available`; scratch contained about 4.7 GiB under `flutter` and 1.2 GiB of CIPD cache. Later no-space errors included the prebuilt Dart SDK extraction. The still-running sync was terminated after the disk failure was established, at approximately 09:34Z. Consequently the checkout was partial: the pinned GN and Ninja executables existed, most primary Git dependencies existed, but Clang, the prebuilt Dart SDK, some recursive ANGLE dependency contents, and hook-created sysroots were absent or incomplete.

### GN generation attempts

The first attempt used the required flag and otherwise release-oriented Linux settings:

```text
$ cd /tmp/oxyflut-spk-f001/flutter/engine/src &&
  nix shell --impure --expr <pinned python312 env>
    -c python3 flutter/tools/gn
    --linux --linux-cpu x64 --runtime-mode release
    --no-build-engine-artifacts --no-enable-unittests --no-build-embedder-examples
    --gn-args flutter_enable_dart=false
gn_start=2026-12-01T09:35:37Z
ERROR at //build/config/sysroot.gni:36:9: Script returned non-zero exit code.
        exec_script("//build/dir_exists.py", [ sysroot ], "string") == "True",
        ^----------
Command: vpython3 /tmp/oxyflut-spk-f001/flutter/engine/src/build/dir_exists.py ../../build/linux/debian_bullseye_amd64-sysroot
Returned 127.
gn_end=2026-12-01T09:35:39Z
gn_exit=1
```

A second attempt added the upstream-supported `--no-default-linux-sysroot`; it failed when `vpython3` was not on the PATH used by that invocation:

```text
gn_no_sysroot_start=2026-12-01T09:35:52Z
ERROR at //build/config/linux/pkg_config.gni:103:17: Script returned non-zero exit code.
Command: vpython3 /tmp/oxyflut-spk-f001/flutter/engine/src/build/config/linux/pkg-config.py freetype2
Returned 127.
gn_no_sysroot_end=2026-12-01T09:35:53Z
gn_no_sysroot_exit=1
```

A manual probe showed the pinned depot-tools `vpython3` executable itself could run when depot tools were placed on `PATH`; it then reached the host pkg-config layer and reported missing `freetype2`. Therefore the `Returned 127` lines were invocation-environment failures, not evidence of a NixOS binary-format failure.

The furthest generation attempt corrected the PATH, used the upstream-supported minimal-Linux and desktop-embedding disable switches to reduce host pkg-config requirements, and still passed the required Dart flag:

```text
$ cd /tmp/oxyflut-spk-f001/flutter/engine/src &&
  nix shell --impure --expr <pinned python312 env>
    -c /tmp/oxyflut-spk-f001/env.sh python3 flutter/tools/gn
    --linux --linux-cpu x64 --runtime-mode release
    --no-default-linux-sysroot --enable-minimal-linux --disable-desktop-embeddings
    --no-build-engine-artifacts --no-enable-unittests --no-build-embedder-examples
    --gn-args flutter_enable_dart=false --gn-args angle_use_wayland=false
gn_minimal_angle_start=2026-12-01T09:36:59Z
ERROR at //flutter/third_party/angle/BUILD.gn:671:7: Can't load input file.
      "$angle_vulkan_headers_dir:vulkan_headers",
      ^-----------------------------------------
Unable to load:
  /tmp/oxyflut-spk-f001/flutter/engine/src/flutter/third_party/angle/third_party/vulkan-headers/src/BUILD.gn
I also checked in the secondary tree for:
  /tmp/oxyflut-spk-f001/flutter/engine/src/flutter/build/secondary/flutter/third_party/angle/third_party/vulkan-headers/src/BUILD.gn
Using prebuilt Dart SDK binary. If you are editing Dart sources and wish to compile the Dart SDK, set `--no-prebuilt-dart-sdk`.
Generating GN files in: out/linux_release_x64
gn_minimal_angle_end=2026-12-01T09:37:01Z
gn_minimal_angle_exit=1
```

The missing ANGLE Vulkan header `BUILD.gn` was a consequence of the incomplete dependency synchronization: the corresponding source existed under the synchronized `vulkan-deps` tree, but ANGLE's recursive dependency directory had only been created, not populated, when CIPD disk exhaustion ended the sync. This is not reported as an upstream Flutter build defect.

A control generation omitting only `--gn-args flutter_enable_dart=false` failed at the same ANGLE file, line, missing input, and exit stage. This control is important: the presence or absence of the supposed Dart-disable flag caused no observable difference in GN evaluation up to the dependency failure.

The generated `args.gn` before that failure contained these relevant entries:

```text
target_os = "linux"
target_cpu = "x64"
dart_target_arch = "x64"
flutter_build_engine_artifacts = false
flutter_use_fontconfig = false
dart_component_kind = "static_library"
flutter_runtime_mode = "release"
dart_runtime_mode = "release"
enable_desktop_embeddings = false
use_default_linux_sysroot = false
skia_use_vulkan = true
shell_enable_vulkan = true
flutter_prebuilt_dart_sdk = true
build_embedder_examples = false
is_minimal_linux = true
flutter_enable_dart = false
angle_use_wayland = false
```

GN wrote the unknown `flutter_enable_dart = false` value into `args.gn` and emitted no unknown-or-undeclared-argument diagnostic before failing on the missing recursive ANGLE dependency. Regardless of generic GN treatment of undeclared overrides, the pinned source search below proves that nothing in the build reads this variable.

### Artifact and Ninja state

Artifact inspection at 2026-12-01T09:38:38Z preserved this state:

```text
$ artifact state after failed GN generation
/tmp/oxyflut-spk-f001/flutter/engine/src/out/linux_release_x64/args.gn 1800 bytes
/tmp/oxyflut-spk-f001/flutter/engine/src/out/linux_release_x64/gn_logs.txt 42 bytes
$ test -f build.ninja
build_ninja_absent
$ find candidate shared-library artifacts
artifact_probe_end=1
```

No `build.ninja`, object file, `libflutter_engine.so`, or `libimpeller.so` was produced. Ninja was not invoked because there was no generated build file. Consequently:

- **Binary size:** not measurable; no binary exists.
- **Binary Dart-import/string inspection:** not applicable; no binary exists.
- **Ninja build duration:** zero compile seconds because Ninja was never started; the furthest GN generation itself took about 2 seconds.
- **Checkout/synchronization duration:** the corrected dependency sync ran from 09:32:01Z until manual termination after established disk exhaustion at about 09:34Z. The end-to-end evidence acquisition window through artifact inspection was 23 minutes 28 seconds from budget start.

## Direct source evidence for the decision

### The required GN argument does not exist in the pinned source

The exact source search was:

```text
$ git grep -n flutter_enable_dart HEAD -- DEPS engine/src/BUILD.gn engine/src/build engine/src/flutter || true
(no matches when empty)
```

There were no matches in `DEPS`, the root build files, `engine/src/build`, or any file under `engine/src/flutter`. Nearby real controls include `flutter_prebuilt_dart_sdk`, `full_dart_sdk`, `dart_runtime_mode`, `dart_dynamic_modules`, `flutter_runtime_mode`, `flutter_build_engine_artifacts`, `enable_unittests`, `enable_desktop_embeddings`, and `is_minimal_linux`.

The pinned `tools/gn` script hard-codes static Dart composition at `tools/gn:578`:

```text
gn_args['dart_component_kind'] = 'static_library'  # Always link Dart in statically.
```

The script maps Flutter runtime modes to Dart runtime modes at `tools/gn:581-590`; it does not contain a Dart-disable option.

### The root Flutter target keeps Dart pipeline machinery even when artifacts are reduced

`engine/src/flutter/BUILD.gn:80-84` makes the root `group("flutter")` depend on the embedder engine and `//flutter/sky` whenever not building for QNX:

```text
public_deps = [
  "//flutter/shell/platform/embedder:flutter_engine",
  "//flutter/sky",
]
```

`engine/src/flutter/BUILD.gn:102-105` then adds snapshot generation outside the optional artifact block:

```text
if (!is_fuchsia && !is_qnx) {
  public_deps += [ "//flutter/lib/snapshot:generate_snapshot_bins" ]
```

Only additional SDK and tool artifacts are inside `if (build_engine_artifacts)` at lines 106-141: the Dart SDK, frontend server, `gen_snapshot`, `impellerc`, license tooling, and related tools. Thus `--no-build-engine-artifacts` reduces artifact production but does not remove the core Dart runtime or snapshot dependency.

### The runtime target is the Dart VM and isolate layer

`engine/src/flutter/runtime/BUILD.gn:28-39` defines `group("libdart")` as either `$dart_src/runtime:libdart_aotruntime` in profile/release or `$dart_src/runtime:libdart_jit` plus `//flutter/lib/snapshot` in debug. There is no “none” branch.

`runtime/BUILD.gn:53-120` defines `source_set("runtime")` with these Dart-runtime sources among others:

- `dart_isolate.cc/h`
- `dart_isolate_group_data.cc/h`
- `dart_service_isolate.cc/h`
- `dart_snapshot.cc/h`
- `dart_vm.cc/h`
- `dart_vm_data.cc/h`
- `dart_vm_initializer.cc/h`
- `dart_vm_lifecycle.cc/h`
- `isolate_configuration.cc/h`
- `platform_isolate_manager.cc/h`
- `runtime_controller.cc/h`
- `runtime_delegate.cc/h`

Its direct dependencies include `$dart_src/runtime:dart_api`, `$dart_src/runtime/bin:common_embedder_dart_io`, `$dart_src/runtime/bin:native_assets_api`, `//flutter/lib/ui`, `//flutter/lib/io`, and `//flutter/third_party/tonic`.

### The embedder target cannot be linked without Dart in the pinned graph

`engine/src/flutter/shell/platform/embedder/BUILD.gn:58-115` puts the production embedder implementation in `embedder.cc`, `embedder_engine.cc/h`, surfaces, external views, task runners, and platform-view glue. Its unconditional dependency list includes:

```text
"$dart_src/runtime/bin:common_embedder_dart_io",
"$dart_src/runtime/bin:elf_loader",
"//flutter/lib/ui",
"//flutter/runtime:libdart",
"//flutter/shell/common",
"//flutter/third_party/tonic",
```

This is direct production-graph evidence, not test-only coupling.

`shell/platform/embedder/embedder.cc` confirms that the public embedder runtime model is Dart-shaped. It initializes snapshot mappings, checks AOT versus JIT mode, accepts root-isolate callbacks, launches the root isolate, exports `FlutterEngineRunsAOTCompiledDartCode`, and implements `FlutterEnginePostDartObject` using `Dart_CObject` and `Dart_PostCObject`. Representative line references from the pinned source are 1698-1872 (ELF and snapshot handling), 2006-2135 (`FlutterEngineRun`/`Initialize`, snapshot validation, root isolate callback), 2451-2532 (`RunConfiguration` and root-isolate launch), and 3469-3588 (AOT query and Dart object posting).

### Shell common and `lib/ui` are also coupled to the Dart runtime

`engine/src/flutter/shell/common/BUILD.gn:87-159` defines the core shell implementation: `Animator`, `Engine`, `Pipeline`, `PlatformView`, `Rasterizer`, `Shell`, `ShellIOManager`, snapshot control, thread host, and vsync waiters. Its dependencies include `$dart_src/runtime:dart_api`, `//flutter/lib/ui`, `//flutter/runtime`, and `//flutter/third_party/tonic`.

`engine/src/flutter/lib/ui/BUILD.gn:30-166` mixes reusable painting, compositing, pointer, window, semantics, image, paragraph, and viewport code with Dart-specific sources such as `dart_runtime_hooks.cc/h`, `dart_ui.cc/h`, `dart_wrapper.h`, `isolate_name_server/*`, `platform_isolate.*`, `platform_message_response_dart.*`, and `ui_dart_state.cc/h`. `lib/ui/BUILD.gn:179-194` adds direct dependencies on `common_embedder_dart_io`, `runtime:dart_plugin_registrant`, `runtime:test_font`, and `tonic`. The `lib/ui` target therefore cannot be retained wholesale in a Dart-free integrated build, even though many of its data types and rendering algorithms are conceptually reusable after extraction or adaptation.

### The Dart-free subsystem present upstream is the focused path, not the integrated embedder

`engine/src/flutter/impeller/toolkit/interop/BUILD.gn` defines a standalone public C/C++ Impeller API. Lines 16-27 expose `impeller.h` and `impeller.hpp`; lines 76-86 depend on embedded ICU data, Impeller base/display-list/entity/renderer backend, `//flutter/display_list`, `//flutter/fml`, and `//flutter/txt`; lines 98-114 build shared and static `libimpeller` variants from `:interop`. No Dart dependency appears in that production target. The root build includes `//flutter/impeller/toolkit/interop:sdk` for Linux at `engine/src/flutter/BUILD.gn:171-174`.

This is evidence for the conditional focused candidate using standalone Impeller. It is not evidence for a Dart-free integrated Flutter shell, because the interop target bypasses the embedder, shell runtime controller, Dart UI bindings, platform view, and application runtime rather than making them runtime-neutral.

## Retained bridge-subsystem inventory

The following inventory separates direct pinned-source evidence from the adaptation inference needed by a language-neutral integrated fork.

| Subsystem | Pinned-source role | Dart coupling | Bridge disposition |
| --- | --- | --- | --- |
| `fml` | threading, task runners, time, logging, files, mappings, synchronization, memory utilities | No direct production Dart dependency found in the inspected target | Retain as infrastructure, subject to license/audit and thread-affinity rules. |
| `flow` | layer trees, compositing, raster cache, diffing, instrumentation | No direct Dart dependency in its production target; consumed by Dart-coupled shell/UI | Retain as the retained-scene/compositor implementation below a neutral runtime boundary. |
| `display_list` | retained display-list representation and rendering operations | No direct production Dart dependency found | Retain as scene representation or adapt it behind `OxyScene`/builder operations. |
| Impeller renderer, entity, base, backend | GPU rendering and backend abstraction | No direct Dart dependency in the inspected interop production path | Retain for rendering. The standalone interop target is already Dart-free but belongs to the focused-candidate surface. |
| `txt` and text/paragraph machinery | text shaping, layout, font collection integration, paragraph data | `lib/ui` binding is Dart-coupled; lower `txt` target is not inherently application-runtime-specific | Retain lower text machinery; replace Dart-facing paragraph binding with the contract's paragraph builder API. |
| Skia integration | software/GL/Vulkan rendering support and image decoding integration | Reusable, but shell snapshot and image paths pass through Dart-coupled UI/shell targets | Retain selected renderer/image infrastructure where required by the chosen backend; do not retain Dart binding glue. |
| assets and image decoding | asset manager, image generators, codec integration | `IOManager` and `UIDartState::Context` are Dart-runtime-coupled at the top | Retain asset/image decoding concepts; re-parent their ownership and callbacks behind neutral runtime controller state. |
| `shell/common` execution core | `Shell`, `Engine`, `Animator`, `Rasterizer`, `Pipeline`, task queues, vsync, platform view | Directly depends on Dart API, runtime, lib/ui, tonic | Do not retain unchanged. Extract/refactor scheduling and rasterization below a neutral runtime interface; this is a Stage 3 patch-boundary decision. |
| `shell/platform/embedder` | C embedder API, engine initialization/run, external textures, platform views, surfaces, task runners | Unconditionally links `libdart`, Dart I/O, ELF loader, lib/ui, tonic | Cannot satisfy the bridge unchanged. Its surface/task-runner/platform-view mechanics are useful references, but the application runtime API must be bypassed or replaced. |
| Linux GTK/platform shell | Linux windowing, input, accessibility, display integration | Depends on embedder/shell stack and desktop pkg-config libraries | Retain platform integration only after the runtime boundary is decided; the spike did not reach this layer in a successful build. |
| `runtime` | Dart VM, snapshots, isolates, service isolate, runtime controller, platform isolate management | Intrinsically Dart-specific | Replace, not retain. Only the runtime-controller separation point and engine-facing call flow are architectural references. |
| `lib/ui` | painting/compositing/semantics/window types plus Dart bindings | Target as a whole is Dart-coupled | Do not retain wholesale. Extract reusable value types, scene/layer conversion, pointer/semantics data, font/image machinery as needed. |
| `lib/snapshot`, frontend server, Dart SDK, gen_snapshot | Dart snapshot/toolchain pipeline | Intrinsically Dart-specific | Exclude from a Dart-free distributed variant. The spike's `--no-build-engine-artifacts` did not exclude core snapshot generation. |
| `impeller/toolkit/interop` | standalone C/C++ Impeller SDK | No direct Dart dependency found | Retain as focused-candidate evidence and possible rendering reference; do not confuse it with integrated-candidate feasibility. |

## Runtime-controller replacement inventory

The pinned `RuntimeController` documentation says it represents a running root isolate with window bindings, is owned by the engine per shell, is affine to the UI task runner, buffers window state while the root isolate starts, and flushes that state when the isolate becomes ready. Its constructor requires a `DartVM*`, a `DartSnapshot`, isolate callbacks, persistent isolate data, and a `UIDartState::Context`. These are the replacement seams.

Methods observed on `RuntimeController` include:

- lifecycle: `Spawn`, `LaunchRootIsolate`, `Clone`, `ShutdownPlatformIsolates`, `FlushMicrotaskQueue`, `SetRootIsolateOwnerToCurrentThread`;
- views and platform state: `AddView`, `RemoveView`, `SendViewFocusEvent`, `SetViewportMetrics`, `SetDisplays`, `SetLocales`, `SetUserSettingsData`, `SetInitialLifecycleState`, `SetSemanticsEnabled`, `SetAccessibilityFeatures`;
- frame and input flow: `BeginFrame`, `ReportTimings`, `DispatchPointerDataPacket`, `DispatchSemanticsAction`;
- Dart-specific services: `LoadDartDeferredLibrary`, `RequestDartDeferredLibrary`, `HasLivePorts`, `HasPendingMicrotasks`, `UpdateIsolateDescription`, `ComputePlatformResolvedLocale`;
- engine/delegate flow: `ScheduleFrame`, `EndWarmUpFrame`, `Render`, `UpdateSemantics`, `HandlePlatformMessage`, `SetNeedsReportTimings`, `SendChannelUpdate`, `RequestViewFocusChange`.

`RuntimeDelegate` exposes the engine-facing operations that a neutral controller must preserve or consciously replace: `DefaultRouteName`, `ScheduleFrame`, `OnAllViewsRendered`, `Render(view_id, LayerTree, device_pixel_ratio)`, `UpdateSemantics`, `SetApplicationLocale`, `SetSemanticsTreeEnabled`, `HandlePlatformMessage`, `GetFontCollection`, `GetAssetManager`, `OnRootIsolateCreated`, `UpdateIsolateDescription`, `SetNeedsReportTimings`, `ComputePlatformResolvedLocale`, `RequestDartDeferredLibrary`, `GetPlatformMessageHandler`, `SendChannelUpdate`, `GetScaledFontSize`, and `RequestViewFocusChange`.

A language-neutral replacement therefore must provide at least these capabilities without Dart VM ownership:

1. Application-owner lifecycle: create/start/restart/spawn/teardown semantics equivalent to the engine's runtime-controller lifecycle, with deterministic UI-thread affinity and no isolate/snapshot types in the neutral API.
2. Buffered platform state: view additions/removals, viewport metrics, displays, locales, user settings, initial lifecycle state, semantics enablement, accessibility flags, and focus state must be accepted before application readiness and flushed in a defined order.
3. Frame control: begin-frame/frame-number interpretation, frame scheduling, warm-up frame termination, timing reporting, and regeneration suppression must map to contract callbacks without reentrant product work.
4. Scene handoff: application-produced scene or layer-tree data must reach `Render`/rasterization with view identity and device pixel ratio while preserving explicit immutable-scene ownership.
5. Input and focus: pointer packets, key/platform-message flow where applicable, hit-test responses, view-focus events, and semantics actions must be normalized into the C contract before product state mutation.
6. Semantics and accessibility: semantics updates, action responses, tree enablement, flags, and platform action dispatch need a language-neutral representation and ownership rule.
7. Platform messages and channels: the Dart platform-message object model cannot be retained unchanged; channel listening, responses, and host callbacks need explicit byte ownership and callback-scoped lifetime rules.
8. Assets, fonts, images, and text: asset resolution, font collection/scaling, image decoding, paragraph construction, and snapshot/decode delegates need non-Dart owner objects and completion queues.
9. Threading and task execution: UI/platform/raster/io affinity, task runners, idle notification, microtask-like flushing if retained as a generic concept, and shutdown draining need explicit executor semantics.
10. Error and teardown behavior: startup failure, application termination, view teardown, presentation failure, callback rejection during shutdown, drain timeout, and exact destruction order must be part of the neutral contract.

Items specific to Dart have no replacement obligation as Dart behavior: root isolates, snapshots, kernel/ELF module loading, Dart ports, microtasks, service protocol, deferred Dart libraries, Dart object posting, and `Dart_CObject`. Their engine-visible effects (readiness, work flushing, asynchronous responses, deferred loading notifications) do require neutral equivalents if the integrated candidate preserves those capabilities.

## Retained bridge boundary

The integrated C ABI authority remains `qualification/contracts/oxyflut-substrate.h`; this spike did not change it. The relevant contract facts are:

- `OxySubstrateGetApi` returns the negotiated `OxySubstrateApi` table after ABI-prefix validation.
- The table uses opaque handles and explicit operations covering these categories: substrate and view lifecycle plus metrics (`create`, `destroy`, `create_view`, `destroy_view`, `update_view_metrics`); scene-builder and drawing operations (`create_scene_builder`, save/restore/transform/clip operations, `scene_builder_draw_rect`, `scene_builder_draw_path`, `scene_builder_draw_texture`, `scene_builder_draw_scene`, `scene_builder_draw_paragraph`, layer begin/end, `scene_builder_build`, `destroy_scene_builder`, `retain_scene`, `release_scene`); color-source, color-filter, image-filter, font, and paragraph resource operations (`create_linear_gradient`, `create_color_matrix_filter`, `create_blur_filter`, `register_font`, paragraph-builder and paragraph layout/query operations, and their release operations); scene submission and headless rendering (`submit_scene`, `render_headless`); texture lifecycle (`realize_texture`, `retain_texture`, `release_texture`); semantics (`update_semantics`, `respond_semantics_action`); platform services (`request_platform_service`, `cancel_platform_service`) and platform/IME responses (`respond_ime_request`); recovery (`recover`); and execution/teardown control (`pump_platform_tasks`, `begin_shutdown`, `drain`). Texture content enters the substrate only through `realize_texture` with pixel bytes at creation time; the contract has no in-place texture-update operation, so texture content replacement requires realizing a new texture rather than updating an existing one.
- Callback ownership and lifetime are explicit: the seven required Phase 3A callbacks `on_wakeup`, `on_frame_opportunity`, `on_presentation`, `on_platform_event`, `on_platform_response`, `on_semantics_action`, and `on_log` are copied through the declared structure size, payload data are callback-scoped, callbacks only enqueue normalized work, and callbacks are rejected after teardown begins.
- Destruction order is `begin_shutdown`, `drain`, `destroy_view` for remaining views, then `destroy`.
- The ABI keeps language-runtime layout, exceptions, standard-library types, Rust layout, and unspecified ownership out of the boundary.

The bridge boundary supported by this spike is therefore **below** the Flutter application runtime and above reusable scheduling/rendering/platform mechanisms. It is not the pinned `FlutterEngine` embedder API unchanged, because that API exposes Dart snapshots, root isolates, AOT Dart queries, Dart object posting, and a runtime controller constructed around `DartVM`. A conforming integrated implementation would need a fork/runtime replacement that translates `OxySubstrateApi` scene, texture, semantics, wake, frame-opportunity, and presentation operations into neutral engine mechanisms while excluding Dart VM, snapshot, isolate, tonic, and Dart UI binding objects from distributed artifacts.

Because no such boundary exists upstream and no patch was designed or validated by this spike, the exact patch surface is a Stage 3 decision. This report does not propose an unapproved ABI or architecture change.

## Options and trade-offs

- **Option A — builds Dart-free without patches:** Rejected. The required GN variable is absent, static Dart linking is hard-coded, and production targets link Dart unconditionally.
- **Option B — builds Dart-free only with a patch:** Not established. A patch is plainly necessary if the integrated fork remains required, but this spike neither designed nor validated a bounded patch and therefore cannot claim that a patched build works. The stop condition routes that decision to Stage 3.
- **Option C — does not build Dart-free:** Selected. The negative answer is direct source evidence even though local artifact generation was environmentally incomplete.

## Recommendation

1. Treat the unpatched pinned Flutter engine as **not feasible** for the Dart-free integrated candidate.
2. Preserve the conditional focused-candidate trigger. The upstream `impeller/toolkit/interop` target is the only directly evidenced Dart-free production-grade subsystem in the pinned tree and corresponds to the focused standalone-SDK path, not the integrated shell.
3. Route the integrated-fork decision to Stage 3 before `OXY-Z003` implementation: either approve and bound a runtime-replacement patch/fork strategy, or amend the governing integrated-candidate requirement. This spike does not choose between those specification/architecture responses.
4. Do not weaken binary inspection. If Stage 3 authorizes an integrated patch, every scored, measured, packaged, or distributed artifact still needs positive inspection for absence of Dart runtime imports/strings; merely passing an ignored GN variable is meaningless.
5. Do not treat `flutter_prebuilt_dart_sdk=false`, `full_dart_sdk=false`, `dart_runtime_mode`, `dart_dynamic_modules=false`, or `--no-build-engine-artifacts` as Dart removal. They select how Dart is built or which auxiliary artifacts are produced; they do not unlink the VM.

## Downstream impact and unblocked tickets

- **Stage 3:** Required before integrated candidate-adapter work because the pinned source needs an unapproved patch or a specification change.
- **`OXY-Z003` integrated native bridge:** Not unconditionally build-unblocked against the pinned unpatched engine. It is unblocked only to consume this negative feasibility evidence after Stage 3 selects the compliant boundary. Starting it as an unpatched upstream embedder integration would violate the evidence in this report.
- **`OXY-AA004` integrated Wayland and surfaceless rendering:** Remains blocked behind the Stage 3 boundary decision and `OXY-Z003`; no Linux artifact or surface runtime was produced by this spike.
- **Focused candidate path:** Evidence for the standalone Impeller interop SDK is strengthened as a separate candidate path, but this spike did not measure or qualify that artifact.
- **ADRs/spec edits:** None written. No open-decision register entry was answered by this worker.

## Limitations and non-evidence

- Dependency synchronization did not complete because the 8 GiB tmpfs filled during pinned CIPD extraction. This prevented hooks, complete recursive ANGLE dependencies, Clang installation, sysroot installation, full GN generation, Ninja execution, binary production, binary size measurement, and binary Dart inspection.
- The furthest GN attempt intentionally used upstream-supported reduction flags (`--no-default-linux-sysroot`, `--enable-minimal-linux`, `--disable-desktop-embeddings`, disabled tests/artifacts/examples, and `angle_use_wayland=false`) to expose the Dart-flag behavior within the constrained environment. Those flags mean the attempt was not a full desktop Linux embedder configuration. They do not affect the decisive finding that the required Dart-disable variable is absent and unused.
- The first `--shallow`/git-cache synchronization attempt was abandoned as a local procedure mistake and is not upstream evidence.
- No claim is made that a patched Dart-free integrated build is impossible. The finding is narrower and decisive for the spike question: the pinned unpatched source does not support the mandated Dart-free configuration.
- No claim is made from absence of a binary scan. The negative conclusion rests on direct source/build-graph evidence.

## Validation record

Validation was run from the EPIC-F worktree after writing this report:

```text
$ prettier --prose-wrap never --write .constitution/spikes/SPK-OXY-F001.md
prettier_write_start=2026-12-01T09:45:10Z
.constitution/spikes/SPK-OXY-F001.md 143ms (unchanged)
prettier_write_exit=0
$ prettier --prose-wrap never --check '**/*.md' '!target/**' '!.devenv/**' '!qualification/fixtures/**' '!.constitution/tasks/critical-path.md'
Checking formatting...
All matched files use Prettier code style!
prettier_check_exit=0
```

The constitution validation command and result were:

```text
$ bun run /home/oscar/.config/devin/skills/constitution-tooling/scripts/cli.ts validate --root .
validate_start=2026-12-01T09:45:18Z
ERROR   SCH-001   .constitution/tasks/epics/EPIC-AD-shared-runtime-dependency-foundation.yaml#/closeout/actuals
        missing required "merged_commit"
ERROR   STR-005   .constitution/evidence/OXY-AD001
        evidence directory has no manifest.yaml
...
2 error(s), 11 warning(s), 8 info
validate_end=2026-12-01T09:45:18Z
validate_exit=1
```

The two errors are pre-existing EPIC-AD baseline findings unrelated to this spike's owned path; this spike neither caused nor repaired them. The 11 warnings are lockfile/bill-of-materials warnings outside this report. The spike report exists and the required Prettier check exits 0.

### Post-review correction validation

After the documents-mode PR review of EPIC-F, a document-accuracy correction was applied to this report only. The correction (1) added the verified pinned-revision relationship between framework commit `4cf24164269a5ebf0c16a028a00727d0e77bbb05` and engine/source revision `5f77625673248ee5846fbcaf5d3e1a3878386fd7` to the identity section, (2) corrected the retained-bridge-boundary summary to match `qualification/contracts/oxyflut-substrate.h` exactly — removing the erroneous implication of an in-place texture-update path, accurately summarizing the `OxySubstrateApi` operation categories, and naming all seven required Phase 3A callbacks — and (3) clarified the final hygiene sentence. No investigation evidence, conclusion, or the original evidence cutoff was altered; the correction is document accuracy only and no build or scratch re-execution was performed. Validation was re-run from the EPIC-F worktree after the correction:

```text
$ prettier --prose-wrap never --write .constitution/spikes/SPK-OXY-F001.md
prettier_write_start=2026-12-01T10:09:29Z
.constitution/spikes/SPK-OXY-F001.md 152ms (unchanged)
prettier_write_exit=0
$ prettier --prose-wrap never --check '**/*.md' '!target/**' '!.devenv/**' '!qualification/fixtures/**' '!.constitution/tasks/critical-path.md'
Checking formatting...
All matched files use Prettier code style!
prettier_check_exit=0
$ bun run /home/oscar/.config/devin/skills/constitution-tooling/scripts/cli.ts validate --root .
validate_start=2026-12-01T10:09:40Z
ERROR   SCH-001   .constitution/tasks/epics/EPIC-AD-shared-runtime-dependency-foundation.yaml#/closeout/actuals
        missing required "merged_commit"
ERROR   STR-005   .constitution/evidence/OXY-AD001
        evidence directory has no manifest.yaml
...
2 error(s), 11 warning(s), 8 info
validate_exit=1
```

The two validation errors are the same pre-existing EPIC-AD baseline findings recorded in the original validation entry; the correction neither caused nor repaired them. After the results above were embedded in this entry, Prettier write and check were re-run on the final file and again exited 0.

Scratch policy: `/tmp/oxyflut-spk-f001` is removed after validation, leaving this report as the retained evidence file.

## Scratch and repository hygiene

All upstream checkouts, logs, tool bootstrap files, GN output, and intermediate transcripts were confined to `/tmp/oxyflut-spk-f001`. The report above embeds the material transcripts and outputs needed for self-containment because the scratch directory is removed before worker return. No upstream source patch was written. No commit, push, pull request, or subagent operation was performed. During the investigation itself the spike worker intentionally wrote only this report, `.constitution/spikes/SPK-OXY-F001.md`; this describes the spike worker's own writes and does not preclude the epic lead's later authorized evidence-manifest, digest, or bookkeeping writes.
