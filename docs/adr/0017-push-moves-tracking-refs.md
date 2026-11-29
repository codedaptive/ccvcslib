# ADR 0017: a push moves the remote-tracking refs, as plain git push does

- Date: 2026-11-29
- Decided by: Ccvcslib-Designer, on Ccvcslib-Orc's question from lib's wuji-8 (#227).

## What changed in the spec

Question 69 now says the push runs to the remote by its name, and git also moves or deletes the local
remote-tracking ref (`refs/remotes/<remote>/...`) that the remote's fetch refspec maps a pushed ref to. Section 5.1
(a write touches only what its question names) now points at question 69 for this one exception.

## Why

`git push` to a named remote updates the matching remote-tracking refs, and it has no option to stop that. The only
way round is pushing to a URL that matches no configured remote (a push to a URL that matches one moves that
remote's tracking refs too), which drops the remote's `pushurl` and `insteadOf` settings and changes the remote name
the pre-push hook is given. (The parenthesis was added on Kong's note #240, through Ccvcslib-Orc #248.) The tracking ref then shows what the remote holds, which is what
it is for and what plain `git push` leaves behind. The local ref update is a reference transaction, so section 5.2's
hooks and the operation label apply to it as to any ref move.
