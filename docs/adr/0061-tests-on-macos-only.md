# ADR 0061: The tests run on macOS only; Windows and Linux are supported by design

- Date: 2026-12-03
- Decided by: Bob (creator #888), relayed by Ccvcslib-Orc #890; spec text by Ccvcslib-Designer

## What changed in the spec
- Section 13: the suite and the lint run on macOS at the landing gate, and a tag waits only on that. Windows and
  Linux are supported by design and not run. No GitHub Actions or gammaAI run is made or waited on. The README names
  the tags that passed GitHub Actions on three systems and says later tags were not run on Windows or Linux.
- Replaces ADR 0047's gate.

## Why
- Bob stopped all Windows and Linux proof work: portable by design, nothing blocks on proving it.
- Orc proposed clippy for the Windows target on macOS as a further gate. It is left out: Bob's ruling adds no check,
  and adding one is process, not spec.
