# ADR 0026: questions 39 and 46 answer every commit and path git stores

- Date: 2026-11-29
- Decided by: Ccvcslib-Designer, on Designer-Mortar's change (#339, `W4-ccvcslib-change-2026-11-29.md`, "The third
  change"), found when Wuji's reads were moved onto v0.3.0.

## What changed in the spec

- Question 39, `commit_details`:
  - Each person line is split as git's own reader splits it (what `git log --date=raw` prints for `%an`, `%ae`,
    `%ad` and the committer's). A line git reads leniently is answered, never refused: no date gives an empty date,
    and a line with no `<` gives empty fields.
  - A commit whose `encoding` header names another encoding has its message and person lines re-encoded to UTF-8, as
    `git log --encoding=UTF-8` does.
  - A tag or tree id is still `Failed`, never peeled. Bytes that are still not UTF-8 are still `Failed`.
- Question 46, `tree_entry`:
  - The path is `&Path`, so a name that is not UTF-8 can be asked on macOS and Linux.
  - A path starting with `-` is asked as it is. Section 1, rule 4 names this exception: the path goes after `--`
    with `GIT_LITERAL_PATHSPECS=1`.

## Why

- **Wuji answers these today and ccvcslib refused them.** Mortar would stop on repositories git accepts:
  - A file named `-x` stops a commit-files or a join.
  - A commit whose author line has no date stops every save, since saves read HEAD through question 39.
  - A Latin-1 commit that declares its encoding stops a save too.
  - Wuji step 2 is done only when gitio reaches git only through ccvcslib, so these block it as much as W4 and W7 do,
    and they ride the same tag.
- **Git's reader, not a stricter one.** The spec said "raw strings exactly as stored". Lib read that as the stored
  line in one strict shape (`<name> <<email>> <date>`) and refused every other shape. Git reads more, checked on git
  2.56 with commits written by `hash-object --literally`:
  - With no date, `%ad` is empty.
  - With no space before `<` or after `>`, git still reads the name and the date.
  - With text after the zone, `%ad` drops it.
  - With no `<`, all three fields print empty.
  - `git fsck` flags each of these, but `git log` reads each of them, and so does Wuji.
  - For a well-formed line, git's fields are the stored bytes, so the rebuild-the-same-id promise for passing a
    `Person` back to question 54 holds exactly where it could ever hold. Question 54 cannot write a line with no date.
- **Re-encoding by the header** is git's rule, the one `git log --encoding=UTF-8` applies. Checked on git 2.56:
  - A Latin-1 message and name under `encoding ISO-8859-1` came back as `café` and `Aé`.
  - UTF-8 bytes under an `ISO-8859-1` header come back re-encoded (`cafÃ©`), because git follows the header. The
    spec follows git rather than guessing.
  - An unknown encoding name leaves the bytes as stored.
  - `utf8` in lower case is UTF-8.
  - Without a header, Wuji refuses non-UTF-8 text, and question 39 still does.
- **`&Path` for question 46.** A path is bytes on Unix, and Wuji holds and asks with `PathBuf`. Rule 4's refusal of a
  leading `-` keeps a caller's value from reaching git as an option. Question 46's path goes after `--` and is read as
  a literal path, so it cannot be one. The narrowing is made for question 46 only, the one Wuji asked about. The
  other questions that take paths after `--` are unchanged until a caller needs them.
- **Both are API changes:** question 46's argument type, and question 39's answers for commits it used to refuse.
  They ride the same tag as ADRs 0024 and 0025.
