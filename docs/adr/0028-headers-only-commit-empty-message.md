# ADR 0028: a headers-only commit has an empty message, whatever its encoding header

- Date: 2026-11-29
- Decided by: Ccvcslib-Orc (#372), from the spec's own lines, on lib's finding (#371). Written into the spec by
  Ccvcslib-Designer (#373).

## What changed in the spec

Question 39, `commit_details`: a commit whose headers end in a newline at the end of the object, with no blank line
after them, has an empty message whatever its `encoding` header. The clause "as `git log` reads it" is gone.

## Why

- **Checked on git 2.56** with a commit written by `hash-object -t commit --literally`: tree, author, committer and
  `encoding ISO-8859-1`, then nothing. `git fsck --strict` accepts it.
  - `git log --format=%B` prints `ncoding ISO-8859-1`, the encoding line less its first byte, with or without
    `--encoding=UTF-8`.
  - Without the `encoding` header, `git log` prints an empty message (ADR 0027).
- **The answer is the commit's bytes, not git's misreading.** The spec already says the message is every byte after
  the headers' blank line, and such a commit has no bytes there. Taking the header's text as the message would answer
  a header as if it were the message.
- **The spec now says what lib was told.** Orc settled it for lib's build in #372.
