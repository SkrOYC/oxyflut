# Spike report for OD-05

## Question and budget

Can a bounded port of Starling’s runtime-controller and build-graph changes produce a Dart-free Linux x64 engine at Oxyflut’s pin while retaining Flutter’s shell, animator, and rasterizer? The project owner approved a three-point scratch proof. A positive result requires an ELF shared library with Dart runtime code absent from the link inputs and binary, plus a headless frame callback on the UI task runner and clean shell teardown.

This follows [Epic F](SPK-OXY-F001.md), which established that the unpatched pin links Dart and supplies no effective `flutter_enable_dart` argument. The scope is the engine boundary. Epic Z owns the Oxyflut bridge, and Epic AA owns Wayland presentation. [TechSpec interview](../reports/2026-12-02-interview-techspec.md)

## Reproduction inputs

- Host `thinkpadp14s`, x86_64 NixOS. The scratch checkout, temporary files, and caches were placed on the disk-backed filesystem. It had 264 GiB free at preflight. The build uses `taskset -c 0-7` and `ninja -j 8` for the owner’s eight-thread CPU limit.
- Framework commit `4cf24164269a5ebf0c16a028a00727d0e77bbb05`, whose `bin/internal/engine.version` identifies engine `5f77625673248ee5846fbcaf5d3e1a3878386fd7`. A direct diff verified that the two commits have identical `engine/src` and `DEPS` content.
- Depot tools `580b4ff3f5cd0dcaa2eacda28cefe0f45320e8f7`, GN `2285 (81b24e01531e)`, Ninja `1.11.1`, and Clang from the pinned DEPS lock. The host Python environment matches the prior spike’s Python 3.12.14 dependency set. `gclient sync --no-history --nohooks -j 4` completed, followed by `gclient runhooks`, including installation of the pinned x64 sysroot.
- Starling’s [controller substitution](https://github.com/starling-build/starling-engine/commit/9441985810454e1664b9c018192a9c21fe90084d) and [Dart removal](https://github.com/starling-build/starling-engine/commit/082739678cf39a7d73afb2fea23010f2f87f97e8). The isolated Dart-removal diff touches 33 files. Applying it to the Oxyflut pin rejected 27 hunks across 11 existing files and referenced three files absent from the pin. The experiment therefore adapts the design to the pinned source.

## Baseline and port

The stock control used `flutter/tools/gn --linux --linux-cpu x64 --runtime-mode release --embedder-for-target --no-build-engine-artifacts --no-enable-unittests --no-build-embedder-examples`. Explicit Linux generation needed ANGLE’s headless options from the same pinned wrapper’s host-build branch. These options turn off ANGLE X11 and Wayland test integration and point it at the already pinned Vulkan dependencies. The control and experiment share that configuration. GN generated 1,140 stock targets, and `gn path` reported the private path from `flutter_engine_library` through `embedder` to `//flutter/runtime:libdart`.

Pass each of the following as a separate `--gn-args` value for explicit Linux generation. Keep the default Linux sysroot.

```gn
angle_enable_commit_id = false
angle_build_all = false
angle_has_astc_encoder = false
angle_enable_libdrm = false
angle_use_x11 = false
angle_use_wayland = false
angle_enable_vulkan_validation_layers = false
angle_vulkan_headers_dir = "//flutter/third_party/vulkan-deps/vulkan-headers/src"
angle_vulkan_loader_dir = "//flutter/third_party/vulkan-deps/vulkan-loader/src"
angle_vulkan_tools_dir = "//flutter/third_party/vulkan-deps/vulkan-tools/src"
angle_lunarg_vulkantools_dir = "//flutter/third_party/vulkan-deps/lunarg-vulkantools/src"
```

The scratch port makes Engine own an injectable runtime-controller interface and constructs a native Shell through its existing platform, I/O, UI, animator, and rasterizer setup. It guards the Dart-specific engine lifecycle and service hooks, splits the UI types and runtime interface from their Dart targets, and adds `flutter_enable_dart=false` to select those native targets. The shared library's scratch entry point exercises the native shell and temporarily takes the place of the Dart-shaped embedder entry points in the Dart-free target.

GN generated the Dart-free graph successfully. It reported a direct private path from `flutter_engine_library` to `//flutter/shell/common:common` and no non-data path to `//flutter/runtime:libdart`. The dependency listing also showed no Dart AOT runtime or tonic target.

## Build and binary evidence

The scratch diff changed 29 engine files, with 1,011 insertions and 85 deletions. It covers the internal controller interface and Engine ownership, the Shell native constructor and worker ownership, the UI and runtime GN split, Dart-specific startup and service guards, and the scratch entry point. The first link exposed a missing `ImageDecoderImpeller` constructor. Adding the pinned Impeller image decoder to the native UI target resolved it in a two-step incremental build.

```text
$ taskset -c 0-7 ../../third_party/ninja/ninja -C out/oxy_od005_native -j 8 -d keeprsp -k 8 libflutter_engine.so
[1/2] CXX obj/flutter/lib/ui/painting/ui_plumbing.image_decoder_impeller.o
[2/2] SOLINK ./libflutter_engine.so
```

The linked file is a 64-bit x86-64 ELF shared object. Its link response file names the original Shell, Engine, Animator, and Rasterizer object files. The response file and link map contained no Dart runtime or tonic objects. The unstripped companion had a symbol table and no matches for the checked Dart VM entry points or linked Dart VM implementations. A string scan of both ELF files found no `dart:isolate`, `dart:io`, `dart:ffi`, or `dart:vmservice`. The stripped file matched the byte output of running the pinned `llvm-objcopy --strip-all` on the unstripped companion. Its dynamic dependencies were `libm.so.6`, `libpthread.so.0`, `libc.so.6`, and `ld-linux-x86-64.so.2`.

| Evidence | SHA-256 |
| --- | --- |
| Stripped library, 7,832,784 bytes | `0488fee726eb58ee4080fbf4c5c0e85a3119a3315bc160f50de8bc36b0db6afa` |
| Unstripped companion | `67a812ba42b2fd56b8efbe85042a88322c0018fb6669793aba8d309e4c9901a5` |
| Link map | `c854a02cf045287a86eaaf2b4796424d70d0febc09abd6634427de3bc6f8dff7` |
| Link response file | `f3ba903ad3da9c7b4a3149bc05b9905d03dfc4693d8c7d11391a246497500af5` |
| Generated GN args | `6d1caa63284fb8a4009089156ce5c431acc23fee806f884296bcea36c8fc9155` |
| Scratch diff | `0c531b73f8d034556023f26071877fdfe2dd269ccb5c0b040cad480c5e67c002` |

## Headless runtime evidence

A separate C loader used `dlopen` with `RTLD_NOW | RTLD_LOCAL` and resolved `FlutterOxyflutScratchProbe` in that exact stripped library. The entry point created Flutter’s platform, raster, UI, and I/O runners and a native stub controller. It called `PlatformView::ScheduleFrame` on the platform runner with timer vsync. The controller checked the running task runner in `BeginFrame`, and the shell shut down before the loader closed the library. The callback wait was bounded at five seconds, and the full loader process had a 30-second timeout.

The audited run and three fresh-process reruns each exited 0 with the same output.

```text
BeginFrame 1 on UI runner: yes
Shell teardown completed.
Scratch engine probe returned 0.
```

## Decision and downstream handoff

**Option B passed the scratch criteria.** The bounded patch demonstrates a Dart-free integrated Linux x64 engine at the pinned revision with a working shell-to-controller frame path. Epic F’s finding still applies to the stock source. This report closes OD-05 and identifies the source areas for Stage 3 to scope the maintained fork.

The probe instantiated a real rasterizer and exercised frame scheduling without a rendering surface. Scene submission, pixels, and Wayland presentation remain for the planned bridge and smoke work. The scratch probe supplied its own exported entry point, and the Dart-enabled build of the patch was outside the proof. Epic Z still requires Wayland candidate-implementation readiness. Epic AA owns the real Wayland frame. OD-01 continues to govern substrate selection. The exact scratch diff was recovered from the discarded checkout and saved as a local research artifact. Its SHA-256 matches the value above. [Epic Z](../tasks/epics/EPIC-Z-integrated-native-bridge.yaml) · [Epic AA](../tasks/epics/EPIC-AA-integrated-wayland-and-surfaceless-rendering.yaml) · [OD-01 and OD-05](../reports/open-decisions.yaml)

The locked project environment passed `docs-check` and constitution validation. Validation reported zero errors and 11 existing stack warnings.
