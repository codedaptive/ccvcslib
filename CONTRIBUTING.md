# Contributing to the Code Chi VCS library

Thank you for your interest in ccvcslib. This document explains how to contribute.

The short version: **contributions are open.** Open an issue to report a problem or propose a question the library
should answer, or open a pull request to contribute code.

---

## Issues: tell us what you know

If you have found a bug, seen git answer differently on your platform or version, or need a question the library does
not answer yet, **open an issue and tell us.** You do not need a fix in hand.

Good issues include what you observed or are proposing, why it matters, your git version (`git --version`) and your
operating system.

How the code moves is worth knowing when you file: development happens in a private tree and lands here as each
change is validated. This repository is downstream of that work.

---

## Pull requests

Pull requests are open and welcome. Before a large change, open an issue first to check the direction: a large patch
can collide with a change already in flight, and accepted patches may be ported to the private tree before the next
release.

The library has a narrow job: answer version-control questions through the `Vcs` trait, with git behind it. A change
that widens it (for example, a public function that runs a git command of the caller's choosing) will not be accepted.

Keep changes focused and describe what the change does and why. Before you send one, run both of these and make sure
they pass:

```bash
cargo test
cargo clippy --all-targets -- -D warnings
```

House rules for the code:

- One public symbol per file in `src/`, with its unit tests in a `*_tests.rs` sibling.
- Tests that run real git go in `tests/` and work in a temporary repository.
- Comments say what the code does now. Keep them true when you change the code.

Your contribution is released under the MIT License in `LICENSE`.

---

## Reporting security issues

**Do not report security-sensitive issues in public.** See [`SECURITY.md`](SECURITY.md) for how to report one
privately.

---

## A note on conduct

Engage in good faith, assume good faith in others, and keep discussion focused on the work. That covers it.
