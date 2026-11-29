# ADR 0022: what each push check means; a delete takes At; a URL as the push remote; no pushes

- Date: 2026-11-29
- Decided by: Ccvcslib-Designer, on Ccvcslib-Orc's questions from lib's wuji-8 (#274, through #276).

## What changed in the spec

Question 69 now says:
- what each `PushCheck` allows and what it answers otherwise: `FastForwardOnly` makes the remote ref or moves it
  forward (else `NotFastForward`), `MustNotExist` makes it only where absent (else `Stale`), `At(id)` makes any move
  or delete while the ref is at `id` (else, an absent ref included, `Stale`); a push of the id the ref already holds
  is `UpToDate` whatever the check;
- a delete under `FastForwardOnly` or `MustNotExist`, or a ref given twice, is `Failed` naming the ref before git
  runs;
- no pushes is an empty list with no run and nothing checked, the remote name included (question 73 says the same of
  the label);
- the remote may be a URL or a path under question 49's name rules; git moves a configured remote's tracking refs
  only when given its name, or a URL written exactly as its URL or push URL.

## Why

- **A delete under `FastForwardOnly`** (lib's pick, kept): plain git deletes without force, so passing it through
  would let a check named "only forward" drop the remote's commits. A delete is never a move forward.
- **A delete under `MustNotExist`** (not lib's pick): it can never delete anything. Git deletes nothing that exists
  under it (`Stale`), and for an absent ref it prints `[deleted]` with the remote warning "deleting a non-existent
  ref" (git 2.56.0, checked in scratch git), which would read as `Pushed` when nothing was removed. Question 52
  already makes the same pairing `Failed` before git runs; question 69 now matches it, so in both a delete names the
  value it deletes. Ccvcslib-Orc's reason for the first point ("a caller who means to delete says `At(id)` or
  `MustNotExist`") is right only for `At`. Wuji deletes only under `At` (mortar
  `crates/land/src/backup/plan_backup.rs:41`), so nothing Wuji does today is refused. Small rework order for lib.
- **Same id, `UpToDate`:** git answers a push of the held id as up to date before it weighs a lease (checked in
  scratch git under `MustNotExist` and under `At` naming another id). A repeated push after a lost answer stays safe.
- **A URL or path as the remote:** question 49's rules refuse only an empty name, a leading `-` and a NUL, and
  mortar's gitio pushed to "a configured name, a path or a URL". Checked in scratch git: a URL equal to the
  configured `url`, or to the `pushurl`, moved `refs/remotes/origin/main`; a second path to the same repository moved
  nothing.
- **No pushes:** nothing would reach git, so nothing needs refusing, as question 52 with no moves already does.
