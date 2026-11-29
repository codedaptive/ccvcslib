# ADR 0018: question 59's file over a folder is Failed; question 57 leaves ignored files out

- Date: 2026-11-29
- Decided by: Ccvcslib-Designer, on Ccvcslib-Orc's questions from lib's wuji-6 (#233, #235).

## Question 59: a file in `from` over a folder in `base`

Question 59 was silent when a path is a file in `from` while `base` holds files under that path. Git refuses the
index write. The spec now says the answer is `Failed` with git's message, and that `TreeWithPathsRefusal` keeps
gitio's five refusals and no others. A sixth refusal would need a read of `base`'s tree before git runs and would
add a case to the enum Wuji matches on; the case is rare, and a caller that meets it sees git's own words. That is
what lib built.

## Question 57: every file git does not ignore

Question 57 said "every file" in the working copy. The spec now says every file git does not ignore: tracked files,
and untracked files not ignored. That is what gitio's snapshot takes and what lib built.
