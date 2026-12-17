# ADR 0087: pushes that also answer the remote's messages

- Date: 2026-12-17
- Decided by: creator #2372 and #2382 (for Bob), a new feature released as 1.1.0, beside the test clean-up;
  Ccvcslib-Orc proposed the shape (#2373); creator #2382 put the messages through the credential mask; the designer
  named the methods and wrote the line rule from git 2.56's output and lib's pick (#2376)
- Asked by: Orc-Wuji (#35216), for Wuji's publish-hotfix fix (their ADR 0106), then Dan

## What changed in the spec
- New questions 69b `push_refs_with_messages` and 69c `push_refs_atomic_with_messages` on `VcsRemotes`, each
  answering `PushReport { outcomes, remote_messages }`.
- `remote_messages`: git's stderr lines that start `remote:`, in order, with the prefix and git's end-of-line
  padding removed, and each URL's user part masked as a failure's args are (section 25).
- Questions 69 and 69a are unchanged and answer the new questions' outcomes; the trait split lists 69b and 69c.
- New section 36 with its checks and tests, and a batch 25 status row.

## Why
- A hook that declines a push says why on the remote's message channel, and the crate dropped it, so Wuji could
  not show the reason.
- Git's own output, read and returned as it is: no policy, within the charter.
- New methods, not a changed answer type, so callers of 69 and 69a are not broken (1.1.0, not 2.0).

## Not changed
- A remote `reference-transaction` guard ends the remote on git 2.56, so its words reach the caller in `Failed`'s
  message, not in `remote_messages`.
- `PushRefusal` keeps its variants; `failed to update ref` stays `Other`.
