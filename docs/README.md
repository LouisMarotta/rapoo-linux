# Documentation

Reading order for contributors and coding agents:

1. [AGENTS.md](../AGENTS.md) — operating rules, safety rails, commands, style.
2. [reverse-engineering.md](reverse-engineering.md) — what the official AHUB 2.0
   bundle contains and how it was analysed. Clarifies **WebHID vs WebUSB**.
3. [protocol.md](protocol.md) — wire formats, report IDs, command tables,
   SMP/CBOR framing, firmware flows, verified vs inferred items.
4. [architecture.md](architecture.md) — workspace boundaries, state/action loop,
   transport abstraction, future backend design.
5. [ui-design.md](ui-design.md) — OEM app survey and the native shell design
   system, pages and interaction model.
6. [security.md](security.md) — threat model, safety rails, privacy, future
   hidraw/udev and firmware risks.
7. [roadmap.md](roadmap.md) — phased plan with acceptance criteria.
8. [adr/](adr/) — architecture decision records.
9. [flatpak.md](flatpak.md) — Flatpak feasibility and constraints.
10. [references/README.md](references/README.md) — external sources, prior art and
   snapshot hashes.

Screenshots of the current native shell live in [assets/](assets/).
