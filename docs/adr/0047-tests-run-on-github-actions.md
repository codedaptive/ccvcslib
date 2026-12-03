# ADR 0047: the tests run on GitHub Actions

- Date: 2026-12-02
- Decided by: Bob, through creator #611; text by Ccvcslib-Designer on Ccvcslib-Orc's #614

## What changed in the spec
- Section 13: the suite and the lint run on GitHub Actions (`.github/workflows/ci.yml`) on `macos-latest`,
  `windows-latest` and `ubuntu-latest` at every push to `develop` and `main`, in place of macOS plus gammaAI's
  Windows and WSL. A tag is cut only after the `develop` push's run is green. The README carries the CI badge and
  names a system as tested only once that run passed at the tagged commit. gammaAI's Windows and WSL are an extra
  check, not a gate. The sentence on tests that cannot hold on a system stays.

## Why
- gammaAI is down until Monday (Bob, creator #611), and nothing is to wait for it. Hosted runners give the same
  three systems on every push.
