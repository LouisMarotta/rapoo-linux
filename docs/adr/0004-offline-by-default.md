# ADR 0004 — Offline by default, no accounts or telemetry

- Status: accepted
- Date: 2026-12-24

## Context

The official web driver includes cloud login (auth.rapoo.cn), ads
(driverapi.rapoo.cn / driverapitest.rapoo.cn), analytics (cnzz), remote assets
and firmware downloads. The user asked for a debloated, fast, secure app.

## Decision

- Ship no HTTP client and make no network calls in milestone 0.
- Do not implement accounts, ads, telemetry, analytics, auto-update or remote
  asset loading.
- Keep firmware download/flash out of scope; if ever added it must be an
  explicit, user-initiated opt-in with integrity checks.

## Consequences

- App works fully offline; privacy and attack surface are minimized.
- Firmware updates are not available in-app (use official tools or a future
  opt-in phase).
- Future features needing data (e.g. firmware `version.json`) must justify
  network access and stay opt-in.
