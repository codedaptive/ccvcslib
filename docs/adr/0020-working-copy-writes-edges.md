# ADR 0020: question 63 refuses a path the tree lacks; questions 64 and 65 worded

- Date: 2026-11-29
- Decided by: Ccvcslib-Designer, on Ccvcslib-Orc's questions from lib's wuji-7 (#250, #252).

## Question 63: a path the tree lacks is Failed

Question 63 was silent on a path `tree` lacks. Lib built it to remove such a path from the index and the files, and
to fail only on a path known to neither the tree, the index nor the files; Ccvcslib-Orc recommended keeping that.
The spec now says a path `tree` lacks is `Failed` naming it, and nothing is written. Why:

- The question writes the named paths from a tree; a path the tree lacks has nothing to write, and removing it
  deletes the file and any local edit to it, which no object holds.
- Its one caller, Wuji's resolve first run (mortar `crates/join/src/write_conflicted_files.rs:29-37`), sorts out the
  paths the tree lacks before it asks and leaves those files on disk on purpose, listing them for the user. Removal
  is a behaviour no caller asked for, and a caller's mistaken path would cost a file.
- A repeat of the same call gives the same answer; with removal, a repeat after a removal fails.

Question 59's removal of a path `from` lacks is not the same case: it builds a tree object and touches no file.
This is a small rework of lib's build.

## Questions 64 and 65

Question 64's branch is a full ref starting with `refs/heads/`; anything else is `Failed` before anything runs.
Question 65 writes over local edits and sets the index to the checked-out revision, staged entries included. Both
are what lib built.
