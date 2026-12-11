# ADR 0078: a configuration key's value, with its scope and file (v0.7.3)

- Date: 2026-12-11
- Decided by: Bob, in the round 3 of his blind README review (creator #13922: Wuji's shared core.hooksPath refusal
  ships "in 0.9.5, not the release after"), required for Wuji 0.9.5; the shape by Ccvcslib-Designer
- Asked by: Orc-Wuji (#1782, #1785), through Ccvcslib-Orc (#1792, #1863)

## What changed in the spec
- New section 28, with question 92 (`config_origin(dir, key) -> Option<ConfigSetting>`): the value git uses for a
  key, its scope (`System`, `Global`, `Local` or `Worktree`) and the absolute path of the file that set it, or
  `None` when no file does.
- Section 12 lists 92 in `VcsReads`. The batch 18 row (with ADR 0077) covers it.

## Why
- Wuji's guard refuses to install its hooks into a `core.hooksPath` that git reads from any scope but local or
  worktree, and names that scope and file. Question 47 says where the hooks are, not where the setting came from.
- A new read-only question, not a widening of question 47: the scope and file belong to any key. Question 47's answer
  stays what every caller already reads.
- `git config --show-scope --show-origin -z --get` (git 2.26+) answers it in one bounded run, with includes and the
  worktree config, as every git the crate runs reads them. The details were checked on 2.56: the last value wins, an
  include takes its includer's scope, and a relative `file:` path depends on where git worked.
- The read runs without the crate's own `-c diff.autoRefreshIndex=false`. `git config` reads no index, and with that
  setting a question for that key would answer the crate's own setting, with scope `command`.
- A key git rejects exits 1, the same as an unset key, but with an error on stderr. So `None` is exit 1 with nothing
  on stderr, and a rejected key is `Failed` with git's words.

## Settled while building (Coord-lib #1879, Ccvcslib-Orc #1881)
- A relative origin needs the top of the working copy, which `git config` does not print. So a second bounded
  read, `git rev-parse --show-toplevel`, runs only then. Its "must be run in a work tree" (exit 128) means no
  working tree, and the origin is joined to `dir`; this was checked on 2.56 in both places where it occurs.
- "A line break" in the refused-key rule means LF or CR.
- (Coord-lib #1889, Ccvcslib-Orc #1890) A relative `GIT_CONFIG_GLOBAL` or `GIT_CONFIG_SYSTEM` makes git print a
  relative origin even outside any repository. There the probe exits 128 with "not a git repository", and the
  origin is joined to `dir`, as for "must be run in a work tree". From a subfolder git reads such a file at the top
  of the working copy (checked on 2.56), so joining to the top names the file git read. The probe, like the read,
  runs without the crate's own `-c`.
- (Kong, on the orc squash oznyunsl; Ccvcslib-Orc #1932) Section 1, rule 6 now names question 92's two reads as its
  second exception to `-c diff.autoRefreshIndex=false`, as section 28 and `git_config_origin.rs` already had it.
