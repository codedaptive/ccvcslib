# ADR 0003: the git-process cap, the version floor and the operation label

- Date: 2026-11-28
- Decided by: Ccvcslib-Designer; the cap itself is Bob's (`PLAN-finish-wuji-2026-11-27.md:36`).

## What changed in the spec

`docs/spec/SPEC-wuji-questions.md` gains sections 6-9: the machine-wide cap of `min(CPUs, 8)` git processes,
question 71 (the version and the 2.46.0 write floor), 72-73 (the operation label and its allowed names), and a
placeholder for W4 pending Bob's answer to CCV-WUJI-HOOKS.

## Why

- **Cap by lock files.** Wuji is many short processes, so a cap inside one process does nothing. Lock files the
  operating system drops on exit count across processes and cannot leak a slot on a crash, on all three systems,
  with the standard library alone.
- **`CCVCSLIB_IN_GIT`.** A hook started by a write that holds a slot must not wait for one, or every hook can wait
  for ever. A marker inherited by the hook is the one thing the child can see; it survives the `GIT_*` scrub.
- **An unusable slot folder runs uncapped.** The cap protects the machine; a question never fails for it.
- **The floor is answered, not enforced.** Reads need none; the caller asks once, rather than every write paying a
  version run.
- **Label names.** The label is the only caller value reaching git's environment; the rule keeps it from redirecting
  git (`GIT_*`), the loader (`LD_*`, `DYLD_*`), the shell or the library's own marker.
