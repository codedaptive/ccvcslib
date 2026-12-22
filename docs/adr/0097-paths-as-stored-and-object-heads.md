# ADR 0097: question 13's paths as stored, and the first bytes of stored objects

- Date: 2026-12-22
- Decided by: Bob put both asks on 1.3.0's list (creator #3569). Ccvcslib-Designer chose the shape, on Ting's ask
  (creator #3541, Ccvcslib-Orc #3543), while Bob was away.

## What changed in the spec
- New section 42, batch 36.
- Question 13: `RevisionEntry::path_bytes()` gives the path as stored, and a name that is not UTF-8 no longer makes
  the answer `Failed`. For such a name, `path` holds the lossy text.
- New question 96, `stored_contents_up_to(dir, ids, max_bytes)`, with a new `GitRun` method, `object_heads`
  (section 38, rule 4).
- Question 46's `TreeEntry` gains no size.
- Build points settled for Coord-lib #3600:
  - question 96 returns a `Result` and is on `Vcs` as question 14 is;
  - `object_heads`' signature is in rule 4's table;
  - a header line over 1024 bytes is `Failed`;
  - `with_path_bytes` is hidden, as `with_size` is;
  - the stream cutter is one pure function in `ccvcslib-run-api`, shared by the real run and the stand-in.
- Not chosen for the cutter: adding a run-api to text edge to the layer table. Rule 2 already puts the cutter in
  run-api, the lowest crate that covers both callers, so Bob's table needs no change.

## Why
- One name Ting cannot change made every walk of that revision fail. Reading a 500 MB blob whole to get its first
  line costs about 1 GB.
- Adding an accessor keeps 1.x's promise (charter, always true 4). `RevisionEntry` cannot be built by literal
  outside the crate, so a new crate-visible field breaks no caller, as `size` did in section 40.
- Git has no partial object read, so the bound has to be in how the stream is read. That is a new way of running,
  so section 38 rule 4 gives it its own `GitRun` method.

## Not chosen
- Changing `path` to bytes, or to `Option<String>`: that breaks every caller, so it would need 2.0 (rule 17 keeps
  the first number at 1).
- Leaving `path` empty for a name that is not UTF-8: questions 12 and 17 read `<revision>:./` for an empty path,
  which is the listing of `dir`'s folder, so an empty `path` passed on reads the wrong thing. The lossy text at
  least shows the name.
- A second listing question with byte paths: Bob named `files_at_revision` itself, and two listings would run the
  same `ls-tree` twice.
- A byte-path read question beside question 96: question 46 already resolves a byte path to an id.
- A size on `TreeEntry`: its fields are public, so a caller can build it by literal, and a new field breaks that
  caller.
