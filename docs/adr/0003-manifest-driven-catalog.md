# ADR 0003 — Manifest-driven device catalog

- Status: accepted
- Date: 2026-12-24

## Context

AHUB 2.0 embeds 108 device manifests describing hardware IDs, HID filters,
driver names, capabilities and UI layouts. Device families differ (mice,
keyboards, bases, dongles) and protocol details vary by driver.

## Decision

- Extract only compatibility metadata from the public bundle into
  `crates/rapoo-core/data/catalog.json` (schema documented in
  `AGENTS.md`/`docs/reverse-engineering.md`), embedded with `include_str!`.
- Use the catalog for stats, filtering, identity display and future
  capability/filter matching.
- Do not vendor images, layouts, firmware or the minified JS bundle.

## Consequences

- App and CLI work offline with zero asset loading and small binary impact
  (~68 KB JSON).
- Catalog is a snapshot (2026-12-24); updates require re-extraction and review.
- Some vendor data is incomplete/normalised (e.g. region typo `globle`, null
  region removed); the app treats `global` as a hint, not a hard gate.
- Full per-model capability matrices remain a future phase.

## Alternatives

- Hardcode a handful of devices: rejected (poor coverage, duplicated data).
- Runtime fetch of manifests from vendor CDN: rejected (network dependency,
  privacy/security, offline failures).
