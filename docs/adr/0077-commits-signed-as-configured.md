# ADR 0077: commits signed as git's configuration says (v0.7.3)

- Date: 2026-12-11
- Decided by: Bob, in the round 3 of his blind README review (creator #13922, to Orc-Wuji and Designer-Wuji: "Signing:
  honour commit.gpgsign in 0.9.5 if at all possible"), required for Wuji 0.9.5; the shape by Ccvcslib-Designer
- Asked by: Orc-Wuji (#1853, corrected #1857), through Ccvcslib-Orc (#1854, #1856, #1858)

## What changed in the spec
- New section 27, with questions 90 (`commit_tree_signed_if_configured`) and 91
  (`commit_with_hooks_signed_if_configured`). Each makes question 54's or question 74's commit, and signs it exactly
  when git's `commit.gpgSign` says to, with a bare `-S`, so git picks the key, the format and the program.
- Question 54 no longer says signing is off "since signing starts a program other than git". It now points to
  question 90; question 74 points to question 91. Both questions are otherwise unchanged.
- Section 1, rule 7: the signing `commit-tree` is never taken as stuck (`BoundedWrite`).
- Section 12 lists 90 in `VcsWrites` and 91 in `VcsHooks`. A batch 18 row is added to the status table.

## Why
- Outside reviewers in Bob's rounds 2 and 3 named Wuji's unsigned commits a blocker, and Bob made the fix required.
- The crate runs no program but git: git runs the signer while making the signed commit asked for, and the crate
  never names, finds or runs a signer. The charter's line on programs (`docs/CHARTER.md:18`) names only hooks. The
  signer is held the way hooks are, and whether the charter names it is Bob's to decide (his next-review list).
  The charter is unchanged.
- `commit-tree` ignores `commit.gpgSign` (checked on 2.56), so dropping `--no-gpg-sign` is not enough. The crate reads
  the setting the way git reads it and passes `-S` when it is true.
- Question 54 runs first, then the signing run. Every refusal and failure of git's own checks then answers exactly
  as question 54's does, and a failure of the signing run is the signer's, with no parsing of git's words. The cost
  is one unreferenced unsigned commit object when signing is on.
- Wuji asked that a prompt fail at once. Checked under a pseudo-terminal on 2.56: ssh-keygen prompted on the terminal
  and waited even with stdin closed, so closing stdin is not enough. A new session (`setsid`) leaves no terminal to
  open, and a passphrase key then fails at once. A key that an agent already holds still signs.
- The signing run is never taken as stuck: a signer waiting on an agent, a graphical pinentry or a hardware key's
  touch uses no cpu, as a git waiting on a busy disk uses none. The 60 s total still bounds it.
- New questions, not a changed signature: Wuji pins the tag, and no other caller changes. `SigningFailed` is a
  variant of each new answer enum (section 5, rule 4), so `VcsError` keeps its four variants (section 25).

## Settled while building (Coord-lib #1869, Ccvcslib-Orc #1871)
- `CREATE_NO_WINDOW` is set on the signing run only, under `cfg(windows)` with std's `creation_flags`; no other git
  gets it.
- The signing run is in a group of its own for every call: its session on macOS and Linux, a job object on Windows.
  At the total limit the whole group is stopped, the signer included, even for a call with no deadline or cancel
  handle. Rule 7's give-up line and section 11's unarmed-call line name this one exception. Before this, 27.5's "a
  signer that waits ... is stopped at the total limit" could not hold for an unarmed call, whose git alone is killed.

## Settled while building (Coord-lib #1894, Ccvcslib-Orc #1896)
- Under a hook, the signing run still starts its own session, so it leaves the parent git's group, and only its own
  total limit stops it. Section 11 and step 6 name this as the exception. Keeping it in the group would mean sharing
  the hook's terminal, which is the prompt this section exists to prevent.
- A signer holding git's pipes open after git exits is bounded by the same total limit. The session's group is then
  stopped, for unarmed calls too (built in `git_run_joined.rs`).
- Kong: the spec cited the charter's "What it does not do" as if it named signers; `docs/CHARTER.md:18` names hooks
  only. Section 27 now says what is true: git runs the signer and the crate runs no program but git, held the way
  the charter holds hooks. Widening the charter's wording is Bob's call and is on his next-review list. The
  charter is unchanged.
- (Coord-lib #1910, Ccvcslib-Orc #1912) Sections 6.1 and 11 now say what section 27 says and lib built
  (`git_run_joined.rs`, `git_wait.rs`). An unarmed signing run frees its slot at git's wait, as every unarmed run
  does, and keeps its group, so the stop at the limit still reaches a signer that holds the pipes. The cap counts
  gits, and a signer is not a git. A failed wait or a failed reader stops the signing run's own group whatever the
  call, and under a hook never the parent's. Section 11's clause "it has no group of its own" had been placed after
  the signing-run exception, so it read as describing the signing run. It now applies only to the ordinary git
  under a hook. No code change.
- (Kong, on the orc squash oznyunsl; Ccvcslib-Orc #1932) Section 1, rule 7 gives the signing run its own reason for
  never being taken as stuck (a signer waiting on an agent, a pinentry or a touch) and keeps the disk-work reason
  for index writers only. The "Why" above no longer says signing is within the charter as settled.

## Not changed
- Question 30 (`commit_index`) keeps signing off. Wuji does not call it; the ask's citation of its file was meant
  for question 74.
- Wuji's other open ask, a cause on `Unavailable` and a retry of a spawn that fails under load (Orc #1861), is
  separate and follows later (Orc #1863).
