# ADR 0006: commits with the repository's hooks

- Date: 2026-11-28
- Decided by: Bob (CCV-WUJI-HOOKS, option (a), relayed by creator, #61).

## What changed in the spec and the charter

- Spec section 9, question 74: `commit_index` (question 30) gains a `CommitHooks` switch, `Off` as today, `On` for
  plain `git commit` with the repository's hooks. A refusal is `Failed` carrying git's output.
- Charter, "What it does not do": one line saying the system's own hooks, run by the system as part of committing,
  are part of committing, not a program the library runs.
- W4 as first asked (run the checks without committing) is not built.

## Why

The library still starts no program but git. Finding and running hooks in the library or in Wuji would copy git's
hook rules (`core.hooksPath`, executable bits, Windows, new hook types) into two places where they drift from git.

## Widened, same day

Decided by: Ccvcslib-Designer, as charter owner, on Ccvcslib-Orc's recommendation (#72, from Kong's question on orc
squash otmxstyo). Bob's option (a) ruled on commit hooks only; this applies its principle (git runs its own hooks,
the library runs none) to reference-transaction and pre-push. The charter line names every operation, not only
committing: "The system's own hooks, run by the system during the operation asked for, are part of that operation;
the library never finds, lists or runs a hook itself." Spec section 5 rule 2 already lets git run
reference-transaction on ref moves (52, 53) and pre-push on a push (69), which Wuji's guard depends on; the line now
says what the spec already does.
