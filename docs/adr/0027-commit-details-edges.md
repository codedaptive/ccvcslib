# ADR 0027: question 39's edges, named

- Date: 2026-11-29
- Decided by: Ccvcslib-Designer, on Ccvcslib-Orc's four points (#361) from Kong's check of lib's build of ADR 0026
  (reads-11a).

## What changed in the spec

Question 39, `commit_details`:
- **The round trip:** the person fields are the stored bytes only for a line in the form git writes. Git's reader
  normalises `-0000`, a short offset, zero-padded seconds and extra spaces before `<`, so those lines do not
  round-trip.
- **No blank line:** a commit whose headers end in a newline at the end of the object, with no blank line after
  them, is answered with an empty message.
- **Encodings:** which encodings convert is what the machine's git converts (its iconv), so the answer can differ
  between platforms for the same commit.
- **Named as `Failed`:**
  - a commit with no `author` line or no `committer` line;
  - headers that do not end in a newline;
  - a message holding a NUL under an `encoding` header other than UTF-8, whether git knows the encoding or not.

## Why

Checked on git 2.56, with commits written by `hash-object -t commit --literally` and read with `git log` and
`git fsck --strict`:
- **Missing author or committer** is a `git fsck` error (`missingAuthor`, `missingCommitter`). Git's own writes never
  make one. Designer-Mortar's asks (a person line with no date, a Latin-1 message under its header) are lenient line
  shapes, not missing headers.
- **Headers with no blank line after them** are accepted by `git fsck --strict`, and `git log` reads them with an
  empty message. Ccvcslib-Orc proposed refusing them, but the spec answers every commit git itself reads, so they are
  answered. Headers that do not end in a newline at all are a `git fsck` error (`unterminatedHeader`) and are
  `Failed`.
- **A NUL under an encoding header:**
  - `git log --encoding=UTF-8 --format=%B` stops at the first NUL whether the encoding is ISO-8859-1, unknown or
    absent.
  - Under a header, the re-encoded message comes only from git's reader, so git gives no whole message to answer.
  - `git fsck` flags any NUL in a commit (`nulInCommit`).
  - Questions 54 and 74 refuse a NUL message, so such a commit cannot be rebuilt anyway.
  - The refusal covers unknown encodings too, so the answer does not depend on which encodings the machine's iconv
    knows.
  - A commit with no encoding header is unchanged: its message is the stored bytes, NUL included.
- **Encodings by platform:** git converts through the system's iconv. Answering what the machine's git reads is the
  rule question 39 already follows, and "the bytes stay as stored" covers an encoding that machine cannot convert.
  The charter's "platform differences stay inside" is about how git is run, not about what a repository's bytes mean
  on a machine.
- **The round-trip sentence** said more than git does. The form git writes is the form question 54 writes, so the
  promise holds where 54's callers need it.
