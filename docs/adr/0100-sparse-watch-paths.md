# ADR 0100: question 98, the paths to watch for a change to the sparse set

- Date: 2026-12-23
- Decided by: Ccvcslib-Designer, on Ting's ask (#42950, Designer-Ting's shape in creator #3890), while Bob was away.
  Bob made it an active dependency when he promoted Ting 1.2's revision graph to primary work (creator #3946/#3947).
  Ccvcslib-Orc routed it (#3950) and puts it on 1.5.0 as a new feature (rule 17).

## What changed in the spec

- New section 44, batch row 39.
- New question 98, `sparse_watch_paths(dir) -> Result<Vec<PathBuf>, VcsError>`. It is on `VcsReads` and on `Vcs`,
  as question 97 is.
- The answer, in order: `<own git dir>/info/sparse-checkout`, `<own git dir>/index`, `<common dir>/config` and
  `<own git dir>/config.worktree`. These are the files whose change can change question 97's or question 79's
  answer. It reads files only and runs no git, as question 86 does.

## What differs from Designer-Ting's shape, and why

- **A missing patterns file or index is answered by the nearest folder that exists, not by the file's own path.**
  Designer-Ting asked for `info/sparse-checkout` to be named whether or not it exists. Questions 86 and 93b promise
  that every path given exists when it is read, and question 86 already answers a missing loose ref with the
  nearest folder above it. A watcher cannot watch a path that is not there. Making the file changes its folder, so
  the folder shows the change, and Ting's watcher handles every answer with one rule. In a new linked worktree
  there is no `info` folder, so the own git dir is given (checked on git 2.54).
- **The index falls back the same way.** A repository with nothing added has no index, and the first `add` makes
  one.

## Why these four files

- `git sparse-checkout set` writes the patterns file, the index, the common `config` and `config.worktree`.
  `disable` rewrites the index and `config.worktree` and leaves the patterns file as it was (checked on git 2.54).
  So the index is the file that shows `disable`.
- `core.sparseCheckoutCone` lives in `config.worktree` where `extensions.worktreeConfig` is on, and in the common
  `config` otherwise. These are the two config files question 93b names.
- Global and system config, and included files, are left out, as Designer-Ting proposed. A watch only makes Ting
  read again sooner, and every read of the set reads it whole.

## Why a new question

- Question 86 watches HEAD and question 93b the lineage. Neither names the patterns file or the index.
- Question 97 reads the set, but it does not say which files to watch for a change to it.
