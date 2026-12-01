# Product vision

Oxyflut is a native user-interface software development kit for developers who build responsive desktop applications. It provides one safe application model for reactive composition, rendering, rich text, input, accessibility, window management, and deterministic testing. Developers retain predictable resource ownership and can ship an application without a secondary application runtime.

## First release

An application developer can build an interface, verify it without an interactive desktop session, and diagnose failures using local records. Extension authors can build custom layouts and controls through the same safe public surface. Application users can edit international text, use assistive technology, and keep working as windows move across displays or output recovers from a fault. [Actors](actors.md) · [Jobs](jobs.yaml)

P0 means release-blocking on every Tier 1 environment unless a capability explicitly states otherwise. The first release requires desktop completeness across macOS, Windows, Wayland, and X11. A platform-specific absence can be marked inapplicable only when cited evidence establishes it. [Capability requirements](capabilities.yaml) · [Scope decisions](out-of-scope/)

Release maintainers use measurements and working probes to establish substrate eligibility. Candidate-independent application work can proceed while the rendering decision is open. The qualification policy defines when candidate-specific work and measurement can begin, how assessors score eligible candidates, and when provisional selection becomes final. [Quality constraints](constraints.yaml) · [Product qualification policy](qualification-policy.md)

## Appendix: Operator preferences

The operator prefers a safe Rust public API and production binaries that neither start a Dart virtual machine nor execute Dart code. The two version-pinned Flutter-derived candidate families are the standalone Impeller C SDK and the full Flutter Engine with a language-neutral runtime boundary. The integrated candidate replaces the application runtime while retaining selected engine subsystems. Starling demonstrates this approach with Swift. The operator favors qualifying the integrated candidate on Linux first. The qualification policy records the binding sequence.

The desktop targets are macOS, Windows through Win32, and Linux through Wayland and X11. The available Linux reference host, `thinkpadp14s`, is one x86_64 machine with an AMD integrated GPU. It runs NixOS with a Hyprland Wayland session, Xwayland for interactive X11 qualification, and Xvfb for headless qualification. The operator prefers pinning the whole system to a Nix distribution package snapshot and accepts the risk of using this session family instead of a mainstream desktop session.
