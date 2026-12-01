# Actors

## Application developer

The primary actor integrates Oxyflut into a desktop application. They need one safe public surface for application state, platform services, rendering, and interaction across desktop environments. They build responsive interfaces and custom controls, verify their behavior headlessly, diagnose failures locally, and ship signed artifacts. Differences in platform behavior can surface late in text editing, accessibility, and graphics recovery. [Jobs](jobs.yaml)

## Framework extension author

An extension author delivers reusable components, layout policies, input recognizers, or drawing abstractions through the safe public surface. Layout, painting, semantics, and input handling all run on performance-sensitive paths. Authors need predictable resource ownership and compatibility across substrate upgrades to deliver extensions that application developers can use safely.

## Application user

An application user works with pointer, keyboard, touch, and text input, sometimes in several languages or across displays with different refresh rates. Their work depends on responsive input, correct text, stable selection and focus, and preserved state when a window changes displays or its output recovers.

## Assistive-technology user

An assistive-technology user discovers content, navigates, edits text, and invokes actions through a keyboard, screen reader, or another accessibility service. Accessibility focus can differ from input focus. Stale nodes, missing role properties, and actions routed to the wrong view can prevent a user from completing a task.

## Release maintainer

A release maintainer verifies, signs, packages, and updates Oxyflut and its rendering substrate for each Tier 1 environment. They need reproducible unsigned payloads, complete license obligations, timely security fixes, and measured upgrade costs. They collect qualification evidence to determine when a candidate can advance or a release can ship. [Qualification policy](qualification-policy.md)

## Operating environment

The operating environment supplies windows, displays, input, accessibility services, memory-pressure notifications, and lifecycle events. It enforces platform contracts and resource ownership. Events can arrive asynchronously or in a different order across services. A loss of display or graphics resources can invalidate presentation while application state remains valid.

## Test and verification harness

The harness supplies deterministic input, independently observes timing, injects faults, and verifies artifacts. It preserves evidence from interactive and surfaceless runs on each Tier 1 environment. Reproducible decisions depend on frozen tools, independent observations, complete raw samples, and comparable platform metrics.
