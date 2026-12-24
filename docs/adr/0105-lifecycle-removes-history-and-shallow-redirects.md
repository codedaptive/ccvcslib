# ADR 0105: Lifecycle removes the history and shallow redirects

- Date: 2026-12-24
- Decided by: Ccvcslib-Designer, on the Neon defensive review of `cb4a631c` (creator #4514), put to the designer by
  Ccvcslib-Orc #4521. A small security fix under section 37's own purpose, with no API change, so it is not a new
  feature waiting on Bob (his scope ruling, creator #4486, keeps the small-fix exception).

## What changed in the spec

- **Section 37.** `Lifecycle` also removes `GIT_SHALLOW_FILE`, `GIT_SUPER_PREFIX`, `GIT_GRAFT_FILE` and
  `GIT_REPLACE_REF_BASE`. Tests: a ZUT on the policy's list, and a ZIT showing question 51 unchanged by an inherited
  graft file.
- **Batch row 43.**

## Why

- Section 37 says `Lifecycle` removes the variables that point git elsewhere or change how it reads. These four do
  both: another shallow file, another graft file, another replace-ref namespace, or a path prefix. The list named
  every other such group but missed these four.
- Section 1, rule 9 already turns grafts and replace refs off on every run except question 51 and question 74's hook
  runs. Those two read history as plain git shows it, on purpose. An inherited variable could still swap in another
  graft file or replace namespace there. With the removal, they see the repository's own.
- Checked on git 2.54: the binary reads `GIT_SHALLOW_FILE`, `GIT_GRAFT_FILE` and `GIT_REPLACE_REF_BASE`. It passes
  the super prefix as `--super-prefix` and no longer reads `GIT_SUPER_PREFIX`, but older git does, and reads keep no
  version floor.

## Not changed

- `Hook` already removed all four.
- Rule 9's explicit settings stay as they are, and every other variable `Lifecycle` keeps (the user's config
  selectors among them) stays kept.
