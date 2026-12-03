# ADR 0034: the cap always held, deadlines and cancellation, capability traits, where the tests run

- Date: 2026-12-02
- Decided by: Bob (through creator, 2026-12-02, items 1, 2, 3 and 5, from a blind outside review; rule: "bring the code up to the
  promises; never weaken the promise to fit the code"); the spec text by Ccvcslib-Designer.

## What changed in the spec

- **Section 6.** The cap holds for every git, question 74's hook runs included. A git started inside a git (a hook's
  question) reuses its parent's slot through `CCVCSLIB_GIT_SLOT`, holding a nested lock file one level deeper, in
  place of `CCVCSLIB_IN_GIT`'s uncapped run. A slot that cannot be used falls to an in-process limit of N places
  (1 for a nested process), never to an uncapped run. The wait for a slot polls `try_lock`, so it can stop.
- **Section 11, new.** `CallControl` (deadline, `CancelHandle`), `GitVcs::under`, and `VcsError::Stopped(Stop)`.
- **Section 12, new.** Five capability traits (`VcsReads`, `VcsWrites`, `VcsWorkingCopies`, `VcsHooks`,
  `VcsRemotes`), each blanket-implemented for every `Vcs`.
- **Section 13, new.** The suite runs on macOS, gammaAI Windows and gammaAI WSL Ubuntu; the README says a system is
  tested only after it passed there.
- Question 74: every run takes a slot.

## Why

- **The cap.** Section 6 promised at most N gits per user, then let two kinds run uncapped: every call when a slot
  file could not be used, and every git a hook's questions start. The nested lock keeps a hook's questions inside
  their parent's slot while the parent git only waits, one at a time per depth, so there is no overrun; each process
  waits only on a lock deeper than any its ancestors hold, so there is no deadlock. ADR 0024's (Wuji's) choice of
  no slot for question 74's hook runs is reversed: under Bob's rule the cap holds there too, and the hook's own gits
  use the slot it holds, so it is not wasted.
- **Deadlines.** The review found a call could wait without end (a slot, a network call, an unlimited write). A
  control given through `GitVcs::under` keeps `GitVcs`'s one public field, which tao builds as a struct literal
  (`GitVcs { policy: GitEnvPolicy::Lifecycle }`, a `const` among them), so no caller's construction breaks. A distinct
  error needs a new `VcsError` variant: callers that match `VcsError` exhaustively (mortar
  `git_error_from_vcs_error.rs`, tao `git_stop.rs`, jin `seam_error_from_vcs.rs`) add one arm when they move to
  v0.5.0. SIGTERM first because git removes its lock files on it; a killed git leaves them.
- **Capability traits, not supertraits.** With `Vcs` as `trait Vcs: VcsReads + VcsWrites + ...` and the methods only
  in the capability traits, a caller holding a concrete `GitVcs` and importing only `Vcs`, as every call site in
  mortar, tao and jin does, no longer finds the methods: checked with rustc 1.95, `GitVcs::default().read()` failed
  with E0599, "items from traits can only be used if the trait is in scope". Keeping every method in `Vcs` and
  blanket-implementing each capability for every `Vcs` keeps them all building, and still lets a caller bound on one
  capability and a test double implement only that one (checked across two crates: a downstream double implementing
  the capability beside the blanket impl built and ran). The cost is each signature written twice, in `Vcs` and in
  its capability.
- **Tests on every system.** The README said Windows builds but tests were not run; Bob's rule is that it say tested
  only where the suite passed.
- **Release.** v0.5.0: a new `VcsError` variant and new public types.
