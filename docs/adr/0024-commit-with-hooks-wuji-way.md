# ADR 0024: the commit with hooks is made Wuji's way (question 74)

- Date: 2026-11-29
- Decided by: Bob (W4-HOOKS, 2026-11-29, mortar #5932: "yes" to Designer-Mortar's option 1), for the shape; the details
  by Ccvcslib-Designer, on Designer-Mortar's change (#335, `W4-ccvcslib-change-2026-11-29.md`).

## What changed in the spec

- Section 9: question 74 is now `commit_with_hooks(dir, tree, parents, message, author, committer) -> HookedCommit`.
  A private index of `tree` is set as question 61 sets one, then `git hook run --ignore-missing` runs pre-commit and
  commit-msg against it. A refusing hook answers `Refused { hook, exit, output }`. Otherwise `commit-tree` (question
  54) makes the commit with the message as commit-msg left it, and the answer is `Committed { commit, message }`. No
  ref moves, and nothing of `dir`'s is written.
- `CommitHooks` goes, and `commit_index` (question 30) is again what it was before question 74. The plain `git commit`
  version of `On` is not built.
- The hook runs give the hooks what `git commit -m` gives them: `GIT_INDEX_FILE`, `GIT_EDITOR=:`,
  `GIT_TERMINAL_PROMPT=0` and `CCVCSLIB_IN_GIT=1`. The caller's locale is kept. They carry no `LC_ALL=C`, no
  `GIT_OPTIONAL_LOCKS=0`, none of rule 9's variables and no `GIT_LITERAL_PATHSPECS`. Rules 4 and 9 name them as
  exceptions.
- Section 6: the hook runs take no slot. Setting the index and the hook runs have no time limit; commit-tree is bounded.

## Why

- **Bob's answer.** ADR 0006 (2026-11-28) made W4 a plain `git commit` in a working copy. Wuji makes its
  squash, commit-files and save commits from trees it builds, never in a working copy, so it could not use that
  without redesigning them. Bob chose to change the library to Wuji's way (W4-HOOKS, option 1). Git still finds and
  runs the hooks through `git hook run`, so the charter's line holds: the library runs no program but git.
- **The private index as question 61 sets it.** Checked on git 2.56 in scratch, in a cone partial copy, with
  `index.sparse` false and true. `read-tree` and then `sparse-checkout reapply` against a private index left the
  real index's bytes and every file's mtime unchanged. An out-of-cone file present on disk stayed where it was, with
  only git's "not up to date" warning. A hook's `git status` showed no out-of-cone path deleted.
- **What `git hook run` does** (git 2.56, checked):
  - It sends the hook's stdout to its stderr, in order, and exits with the hook's code: 7, 128 and 129 each came
    back as given.
  - A hook killed by SIGTERM or SIGKILL comes back as 143 or 137, with "error: ... died of signal N".
  - With `--ignore-missing`, a missing hook and a non-executable one are skipped with exit 0. The latter prints a
    hint unless `GIT_ADVICE=0`, and the hint does not matter on exit 0.
  - It runs the hook at the top of the working copy even when started in a subfolder, and with a relative
    `core.hooksPath` too. In a bare repository it runs the hook in the git dir. The hook gets no stdin.
  - The commit-msg hook gets the file path given after `--`, and its edit is in the file.
  - `git commit -m` gives its hooks `GIT_EDITOR=:` whatever the caller set. The hook runs do the same, so a hook that
    starts an editor cannot hang a run that has no time limit.
- **The commit holds the caller's tree.** `git commit` re-reads the index after pre-commit, so a hook's `git add`
  lands in the commit. Bob's answer makes the commit from the tree with `commit-tree`, as gitio does today, and
  the spec says so plainly so a hook author is not surprised.
- **The hooks' environment.** The library's reading settings exist to make its own answers exact: stored objects,
  English words, literal paths, no optional locks. A hook is the repository's program, and its output is for a
  person. Wuji's own rules give hooks the user's locale and no `GIT_OPTIONAL_LOCKS`. `GIT_LITERAL_PATHSPECS` reaching
  a hook would turn its `git diff --cached -- '*.rs'` into a search for a file named `*.rs`.
- **No slot for the hook runs.** That git waits while the hook runs, which can mean a whole test suite. With N slots
  and a few slow pre-commits, every other git of the user's would wait, unbounded (6.2). Wuji asked that no slot be
  held while a hook program runs (its section C, point 3). Gitio's runner holds none today.
- **A non-UTF-8 or NUL message after commit-msg is `Failed`.** A `String` answer cannot carry it, and commit-tree
  would cut a message at a NUL.
- **Removing `CommitHooks`** changes `commit_index`'s signature and removes a public type, so the tag after this
  breaks the API from v0.3.0. No tool calls `commit_index` with it: Tao pins v0.2.1, whose `commit_index` has
  this signature again, and mortar has not used ccvcslib's commit questions yet.
