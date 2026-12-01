---
id: ADR-0005
status: accepted
date: 2026-08-26
certainty: settled
evidence:
  kind: ruling
  ref: "24f38a6"
  date: 2026-08-29
  note: "The owner approved the platform host allocation and superseded the Ubuntu Linux reference. The follow-up 39441c1 pins NixOS 26.11, and 16e328b requires Wayland for the X11 reference session."
---

# Platform hosts

## Context

The focused candidate must supply complete operating-environment integration. The integrated candidate starts from pinned desktop embedders but can require changes. Both need concrete Tier 1 probes. The Linux reference configuration is `thinkpadp14s` on x86_64 NixOS 26.11 with an AMD Renoir integrated GPU and a Hyprland Wayland session. X11 uses interactive Xwayland and headless Xvfb.

## Decision

Use direct AppKit integration through `objc2` on macOS and direct Win32 integration through the `windows` crate on Windows. Use GTK 4 and GLib on `thinkpadp14s` for Linux, with direct Wayland and X11 crates for independent timing and window-system evidence. The Wayland and X11 paths are one NixOS/Hyprland reference-session family: Wayland is the Hyprland session, interactive X11 is Xwayland, and headless X11 is Xvfb.

The integrated candidate uses the pinned Flutter desktop embedders. All inherited callbacks pass through Oxyflut Platform integration before product state changes.

## Alternatives considered

The earlier Ubuntu 26.04 LTS reference configuration was superseded by the project-controlled NixOS reference. Cross-check the focused candidate through direct host integration and the integrated candidate through normalized callbacks from the pinned desktop embedders.

## Consequences

- Every substrate candidate that enters qualification can use different mechanisms but must satisfy the identical capability baseline and frozen suite.
- The Linux reference-session family uses one Hyprland/Xwayland configuration. Qualification records the risk of relying on that composition.
- Direct platform supplements are permitted only when the shared probe identifies an inherited gap.
- Phase 3B removes unused host dependencies and requalifies package size, memory, licenses, and security.
