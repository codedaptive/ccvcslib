# ADR 0101: release lines need no new ccvcslib question

- Date: 2026-12-24 (drafted 2026-12-23)
- Decided by: Bob, who approved the joint release-lines contract v0.13 (sha256 `f9f28998…`), Wuji's ADR 0131 (sha256
  `7907b7aa…`) and this ADR (sha256 `2c3c55a0…`) as presented (creator #4482, #4491). His scope for ccvcslib: it
  "documents existing operations and adds two agreed ZIT cases, no new API".
- Proposed by: Ccvcslib-Designer, reviewed by Director-Ccvcslib (#4085 to #4102). Wuji's outline v0.1, section 1,
  agrees that no new ccvcslib question is needed, and the joint contract keeps that (sections 2 and 14).
- Linked: Wuji's ADR 0131 for `ccwuji add-release`, in Wuji's `docs/adr/`. Both ADRs cite the joint contract v0.13,
  kept by Designer-Wuji as `ledger/reports/release-lines-joint-contract-v13.md`.

## What changes in the spec

No question is added or changed. `ccwuji add-release` creates, checks and publishes its branches through these
questions, which ccvcslib already answers:
- 1 `resolve_revision`;
- 31 `ref_value`, 32 `refs_under`, 33 `is_valid_ref_name`, 43 `is_ancestor`;
- 49 `remote_refs`, 68 `fetch_ref`;
- 52 `move_refs` with `MustNotExist`;
- 69a `push_refs_atomic` with `MustNotExist`;
- 72 `OperationLabel`.

The spec's words change in one place. A new short section names release lines as a use of these questions, with
the guarantees Wuji relies on (contract sections 3 to 6), so they are written where ccvcslib keeps them:
- a write is made only after every branch is read;
- a present sibling rides in the same write as a guard, `At(id)` to the same id, which moves nothing.
  - Locally the guard is checked under the ref's lock, so any change before the commit fails the write.
  - On a remote the guarded ref is not sent, so it is checked only against the push's advertisement. A change
    before that fails the write; a change after it is not caught (checked on git 2.54, both sides; contract
    sections 3 and 5);
- `Stale` names only the first branch, never its siblings;
- a rejection is `Ok` with an outcome per ref, while any other failure is `Err`, with the remote's state unknown.

That section is section 45, with batch row 41.

Tests that come with that section: two ZIT rows for the accepted same-id guard beside a create.
- One is q52's, in `tests/vcs/git_vcs_ref_writes.rs`: `Moved`, with the guarded ref unchanged.
- One is q69a's, in `tests/vcs/git_vcs_remote_writes.rs`: `Pushed` and `UpToDate`.

The refused cases already have tests (`git_vcs_ref_writes.rs:53-62`, `git_vcs_remote_writes.rs:94-98`), and the
wrapper passes equal ids through unrefused (`update_refs_input.rs:36`, `push_refs_args.rs:43-69`).

## Why

- **The charter draws the line.** ccvcslib carries "the low-level writes Code Chi Wuji makes" and does not "decide
  how a team uses version control". A release line's meaning is how a team uses version control, so it stays in
  Wuji. Creating and publishing its refs is a low-level write.
- **Every guarantee the brief asks for already holds.**
  - Retries are safe. Every branch is read in every store before any write (q31, q49, q43), and only the absent
    ones are created, with `MustNotExist`. So a branch already made, or since moved on, is never written again.
  - A conflict found by the first read is refused before anything is written in any store. One found later, in a
    later round or at a later remote, stops every write still to come. What earlier writes already made in other
    stores stays as it is: no write is undone, and the run's answer lists it.
  - Concurrent runs are compare-and-set on every branch a write creates, locally and on a remote. Locally, a change
    to a guarded present branch before the commit is caught too. On a remote, a guarded branch's change is caught
    only up to the push's advertisement. In every caught case the answer is `Stale`, that write moved nothing in its
    own store, and the run reads again. Writes already made to other stores stand. A change after the advertisement
    is not caught by that run.
  - On a single remote, 69a makes every branch it sends or none. A guarded sibling, which is not sent, is checked
    only up to the push's advertisement. A sibling deleted after that can leave the line on that remote missing it,
    and the next run makes it again (contract section 5).
  - A remote without atomic push fails cleanly (spec section 14, checked on git 2.56).
- **No ref-by-ref fallback.** A remote without atomic push and a lost connection are both `Err(Failed)`, told apart
  only by git's words. So the contract requires atomic publication rather than match the text. If a host turns out
  not to accept `--atomic`, a new question with a typed answer for it is the fix, and existing questions stay as
  they are.
- **A combined "ensure line" question was considered and not proposed.** It would fold the reads and the
  `MustNotExist` writes into one call, but it would give no stronger guarantee. Its push would still leave a guarded
  remote sibling checked only up to the advertisement, because that limit is git's push protocol, not how the
  calls are composed. The composition already checks every branch it creates, and is safe to retry, because a
  rerun reads first and fills only what is absent. A new question would add surface and close no gap.
- **Host-only features stay out.** Branch protection, the default branch and release pages are not git. The
  charter says ccvcslib runs no program other than the version-control system. If they are ever wanted, they belong
  in a provider adapter behind an interface Wuji depends on (house rule 3), in neither ccvcslib nor Wuji.

## What Bob decided

- He approved the contract as drafted (creator #4482). ccvcslib gets no new question: it gets the new section of
  words above (section 45) and the two ZIT rows for an accepted same-id guard beside a create (q52 and q69a).
- A dedicated release-line question in ccvcslib was the other choice. It was not taken.

## Not changed

- Questions 94 and 95 (`set_branch_parent`, `set_trunk`, section 39) stay specced and unbuilt, and no question to set
  a local branch's upstream is added. The contract leaves both out of `add-release` 1.0 (section 12), and Bob's
  approval adds no new API.
