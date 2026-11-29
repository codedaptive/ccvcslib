# ADR 0014: reads refresh no index; the reason for rule 9's scope restated

- Date: 2026-11-29
- Decided by: Ccvcslib-Designer.

## Reads refresh no index

On Designer-Mortar's finding (#162): rule 1.6 adds `-c diff.autoRefreshIndex=false` to every read. Git 2.56.0
rewrites `.git/index` for `git diff`, `git diff HEAD` and `git diff --stat HEAD` after a tracked file is touched,
even with `GIT_OPTIONAL_LOCKS=0`; with the setting it does not. A read that rewrites the index takes its lock and can
make a writer running beside it fail. mortar's gitio already sets it on every read.

## Rule 9's scope, restated (corrects ADR 0012's reason)

On Kong's note (#154, through Ccvcslib-Orc #155): ADR 0012 said the wider choice, rule 9 on every question 1-30,
was left out because it changes answers Tensile, Tao and Jin get. The narrow choice changes some of those too:
questions 1 and 14 serve Tensile, and with a replace ref present they now answer the stored objects. The reason that
separates the two choices is that the narrow one covers only the existing questions Wuji reads, which is what Wuji
step 2 needs. The change to questions 1 and 14 goes in the v0.3.0 tag note.
