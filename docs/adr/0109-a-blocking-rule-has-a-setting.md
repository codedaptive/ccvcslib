# ADR 0109: a rule that blocks has a setting; the git time limits first

- Date: 2026-12-29
- Decided by: Bob. The policy came through creator #4507 (2026-12-24), and Bob picked CCV-OVERRIDE-RULE option A
  through creator #6168. Written by Ccvcslib-Designer.
- Number: 0108 and spec section 49 were used by question 101, which was withdrawn (creator #6007), so they are not
  used again.

## What changed in the spec
- Section 1, new rule 10: a rule the library imposes that refuses or stops something git would do has a setting.
  The default is the rule as written. The setting is a plain value on `GitVcs` or `CallControl`. The refusal or stop
  names the setting, and tests cover both modes. Outside the rule: git's own refusals, requests that cannot be
  answered as asked, and the security boundaries (rule 4's leading `-`, section 8's label names, git only on
  absolute `PATH` entries).
- New section 50: `CallControl::stuck_limit` and `CallControl::total_limit`. The defaults stay 10 s and 60 s. Rule
  7's exceptions are kept: a git never taken as stuck stays so, and a git with no limit keeps none. The stderr stop
  line names the setting. Rule 7 and section 11 point to it.
- The other four blockers (question 12's 64 MiB, no lazy fetch, question 62's untracked check, no prompt) are
  listed in rule 10 and wait for Bob's order.
- New public builders, so 1.8.0 under rule 17. Internal, with no release. Batch row 46.

## Why
- Bob's policy: "every tool-imposed rule that blocks an action needs a configuration option that can override it."
- The git limits came first because eight releases (v0.6.5, v0.6.9, v0.6.13, v1.0.1 to v1.0.5) each lifted them
  for one git.

## Not chosen
- Settings on `GitVcs`: adding a field breaks every `GitVcs { policy }` literal. `CallControl` already carries the
  per-call controls and builds from `default()`.
- An environment variable: the charter keeps values plain, and side effects stay at the edges.
- Putting the setting's name in the `Unavailable` answer: the variant has no text. The stop line on stderr is where
  a give-up is described today.
