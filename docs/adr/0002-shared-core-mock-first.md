# ADR 0002 — Shared core, mock-first, hardware opt-in

- Status: accepted
- Date: 2026-12-24

## Context

We must reverse-engineer and reimplement device software without risking the
user's real mouse, while keeping CLI and GUI behavior identical. Future real
hardware support must be safe and reviewable.

## Decision

- One library crate `rapoo-core` owns protocol codecs, catalog, domain model,
  validation and transport trait. CLI and GUI depend on it and contain no
  duplicated protocol logic.
- Milestone 0 ships only an in-memory `DemoDevice`; the transport trait has
  only `ReplayTransport`. No OS/HID crate is compiled in.
- A future `hidraw` backend is gated by a non-default Cargo feature and an
  explicit runtime flag/consent, read-only first. Writes require backups,
  diff/confirmation and read-back verification. Firmware is out of scope.

## Consequences

- CLI/GUI stay consistent; tests never touch hardware; default builds cannot
  open devices even by mistake.
- Real-device support requires deliberate follow-up work and user consent.
- Demo state is ephemeral until persistence is added.

## Alternatives

- Direct hidraw in the first milestone: rejected (risk to user hardware,
  blocked by "plan/basic UI only").
- Separate protocol implementations in CLI and GUI: rejected (drift/duplication).
