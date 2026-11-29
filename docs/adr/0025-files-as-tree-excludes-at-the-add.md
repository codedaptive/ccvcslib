# ADR 0025: question 57 leaves its excludes out while adding, and takes two kinds of exclude

- Date: 2026-11-29
- Decided by: Ccvcslib-Designer, on Designer-Mortar's change (#336, `W4-ccvcslib-change-2026-11-29.md`, "The second
  change"; CCV-Q57, withdrawn from Bob's list as settled by the plan: Wuji step 2 is not done while gitio keeps its
  own snapshot runs).

## What changed in the spec

- Question 57 now reads `files_as_tree(dir, base, excludes: &[Exclude])`.
- The excludes are left out while the files are taken, never removed afterwards. Nothing under an excluded path is
  taken from disk or hashed, and `base`'s entries under an excluded path stay as `base` has them.
- `Exclude` has two kinds:
  - `Folder(String)`: the folder at the top and at any depth, with everything under it.
  - `Path(String)`: one exact path, never the paths under a folder of that name.
- Each exclude is literal. One with an empty, `.` or `..` part, a leading or trailing `/`, a leading `-` or a NUL is
  `Failed` before git runs.
- Rule 4 names this question's add as a run without `GIT_LITERAL_PATHSPECS`.

## Why

- **The spec said it wrong.** W7 asked for "every file in the folder except the named excludes", starting from a base
  tree. The spec wrote "minus the literal `excludes`", and lib built that as written: add everything, then
  `rm --cached` the excludes. Designer-Mortar checked it on git 2.56 in a repository that tracks `node_modules/`: the
  tree lost `node_modules/` entirely. Every Wuji save there would record the deletion of tracked files, and a build
  folder git does not ignore would be hashed on every save.
- **Two kinds, because Wuji passes two.**
  - Build folders (`target`, `node_modules`, `.build`, and the ones named in Mortar's config, such as `build/out`)
    are left out wherever they appear.
  - A file refused for its size is left out at its exact path only. When such a file replaces a folder the base
    holds, the folder's files are gone from disk and must go from the tree. Mortar's test
    `over_cap_file_replacing_head_directory_is_refused_without_resurrecting_old_children` holds it.
  - A typed exclude says which kind each one is. With one list of strings, the library would have to guess.
- **How it was checked** (git 2.56, in scratch), on a temporary index read from the base, with
  `add -A -- . <excludes>`:
  - `:(exclude,glob)**/<folder>/**` leaves the folder out at the top and at any depth, `build/out` and
    `q/build/out` included. It leaves `qbuild/out` in. A file named `target` is taken.
  - Base entries under an excluded folder stayed. No blob of a changed excluded file or of an untracked one under an
    excluded folder was written.
  - `:(exclude,glob)\<path>` matches that path only. `:(exclude,literal)<path>` also matched a folder of that name
    and kept `big/child` after a file `big` replaced the folder, which is the case Mortar's test forbids.
  - Escaping `\`, `*`, `?` and `[` keeps names literal: `g*b`, `g?b` against `gXb`, `back\slash` and `:colon` all
    matched only themselves.
  - gitio's top-level form `<name>/` with an escaped name failed to match `g*b/`, so the glob form replaces it.
  - `GIT_LITERAL_PATHSPECS=1` turns the magic off: git said "pathspec ... did not match any files". That is why the
    run goes without it, and each exclude is kept literal by its escaping instead.
- **The refusals** keep an exclude meaning one place inside the working copy. An empty part or a `.` or `..` part
  has no such meaning, and a leading `-` is refused for every caller-given path (rule 4).
- **The type change** to `excludes` breaks the API from v0.3.0. No tool calls question 57 yet: mortar moves its
  snapshot onto it only at the tag that carries this.
