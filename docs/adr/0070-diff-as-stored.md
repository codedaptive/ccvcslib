# ADR 0070: the tracked diff as the repository stores it

- Date: 2026-12-09
- Decided by: Bob (creator #1321, not required); spec by Ccvcslib-Designer
- Asked by: Orc-Jin (#27796) and Designer-Jin (#7395), through Ccvcslib-Orc (#1322)

## What changed in the spec
- New question 88, `uncommitted_diff_as_stored`, in `VcsReads` (section 21): question 21's diff with `core.fileMode`
  taken from the repository's configuration instead of pinned to true.
- Section 12 lists it; the status table has batch 13.

## Why
- Question 21 pins `core.fileMode=true` so that Tensile's runners get the same bytes on every machine; section 20 kept
  that. Jin's key needs the change as `git add` would store it from that repository, so a chmod in a repository with
  file modes off must not count.
- Of Orc's three options: changing 21 breaks Tensile's bytes. Leaving Jin to drop mode-only changes means Jin parsing
  git's diff text (`old mode`/`new mode` lines, mixed with content changes), and the charter keeps git's output
  parsing inside the crate. A new question beside 21 leaves every existing caller as it is.
- Only `core.fileMode` differs, since it is the only file-kind setting question 21 pins (`git_uncommitted_diff.rs`);
  `core.symlinks` already follows the repository in both.
- Question 88 also follows section 1, rule 9, as every question from 31 on does: it reads stored objects, never a
  replace ref's or a graft's. Question 21 keeps its view (Ccvcslib-Orc #1327; lib built it so, and the change review
  and Kong's check accepted it).
