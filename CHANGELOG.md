# Changelog

## v0.4.1

First public release.

- The `Vcs` trait and `GitVcs`, which answers it by running git.
- Reads: tracked files and entries at a revision, a file's bytes at a revision, revision resolution, changes between
  revisions, dirty and untracked paths, ignore rules, nested repositories, the working-copy root and the shared store.
- Writes (git 2.46.0 or later; check `meets_write_floor`): stage, commit with or without hooks, set the index, make a
  working copy at a revision, make and record repositories.
- git is found once on absolute `PATH` entries only. At most `min(CPUs, 8)` git processes started by the library run at
  once for each user.
- Revision and path arguments beginning with `-` are never read as options.
