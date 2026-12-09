# ADR 0067: how question 86 reads HEAD and the config

- Date: 2026-12-08
- Decided by: Ccvcslib-Designer, on gaps lib named while building question 86 (Ccvcslib-Orc #1200)

## What changed in the spec
- Section 18, question 86: `ref:` may be followed by any whitespace, none included. The ref name must start with
  `refs/` and have no empty, `.` or `..` part. A missing `config` is read as the files backend, and a `config` that is
  not UTF-8 is `Failed`. A loose ref "exists" when its entry is there, a dangling link included.

## Why
- Git 2.56 reads `ref:refs/heads/x` and `ref:   refs/heads/x` as the same symbolic ref (checked with
  `git symbolic-ref HEAD`), so refusing them would fail on HEADs that git takes.
- A HEAD of `ref: refs/../x` would join a path outside the refs folders. The check sits in question 86, not in
  section 1's rule 3: rule 3 is about caller arguments, and HEAD's text is not one.
- A missing `config` sets no extension, which is git's files default. A dangling link is still the entry that git
  rewrites, so watching it is right.

## Added after v0.6.8 (Kong #1226, through Ccvcslib-Orc #1237)
- The whitespace after `ref:` is named: spaces, tabs, CRs and LFs, which are the characters git's `isspace` takes.
- A ref name holding NUL, CR or LF is `Failed`, as lib already answers. Git never writes such a name for a ref, so no
  HEAD git made is refused. No behaviour changes.
