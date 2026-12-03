# ADR 0032: q57 excludes without `\`, no lazy fetch on reads, question 75 index entries

- Date: 2026-12-02
- Decided by: Bob set the three fixes (milestone 4, v0.4.2; through creator, 2026-12-02). Ccvcslib-Designer chose how
  each is written, on the asks of Ccvcslib-Orc and Coord-lib the same day.

## What changed in the spec

- **Question 57.** The pathspec of an exclude holds no `\` as an escape on any system: `*`, `?` and `[` are written as
  bracket classes (`[*]`, `[?]`, `[[]`), a `\` as `[\\]`, and a path's first character that is not `!` or `^` as a
  bracket class in place of the leading `\`. On Windows an exclude holding a `\` is `Failed("not a usable exclude")`.
  Two edges of git's matching are written down: a path of only `!`, `^` and `/`, and a path named as the pattern text.
  New test cases on macOS, Linux and Windows.
- **Section 1, rule 6.** Every read, questions 1 to 30's included, runs with `GIT_NO_LAZY_FETCH=1`; not
  `remote_refs`, not the writes.
- **Section 1, rule 7.** Question 14, `stored_contents`, runs with no time limit.
- **Section 10, question 75, `index_entries`.** Every index entry with its path, kind, id and stage.
- Status table row 6.

## Why

- **Windows.** Git for Windows reads each `\` in a pathspec as a folder separator, so the leading `\` and the `\`
  escapes split the pattern: 11 of Mortar's 105 Windows failures (Orc-Mortar, 2026-12-01). Bracket classes escape without a
  `\`; checked on git 2.56 (cases in the spec). A `\` cannot be named on Windows at all, and no Windows file name holds
  one, so it is refused there rather than matched wrongly. `[!` and `[^` open a negated class, so those two characters
  are never bracketed; the first other character is.
- **No lazy fetch.** Jin's daily work must never reach the network (Orc-Jin, 2026-12-01); in a partial clone `stored_contents`'
  `cat-file --batch` fetched missing blobs. Only reads get the variable: a write that checks files out in a partial
  clone needs the blobs it fetches, and Wuji's writes keep working as they do. The floor (2.46.0) is above the
  variable's first release (2.44). Checked on 2.56 in a `blob:none` clone.
- **No time limit on 14.** Jin reads some 324 MB in one run (Orc-Jin, 2026-12-01); its size is the caller's, as for the build id's
  reads. A bound that scales with bytes would be a new mechanism for one question.
- **A new question, not a field.** `TrackedEntry` is a public struct; a new field breaks every caller that builds or
  matches it. `index_entries` answers what jin's runners read with `ls-files -s` (Orc-Jin, 2026-12-01), stages included.
- **Patch number.** Only additions and behaviour: no public signature changes, so v0.4.2 holds all three.
