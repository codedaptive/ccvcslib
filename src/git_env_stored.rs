//! `GIT_ENV_STORED`: the per-run variables that make git read the objects as stored (not as a replace ref or a graft
//! shows them) and print no advice hint on stderr.
//!
//! No sibling unit tests: it is a constant, and what it does is git's; its ZITs are in
//! `tests/vcs/git_vcs_stored_objects.rs`.

/// `GIT_NO_REPLACE_OBJECTS=1` (no `refs/replace/` object stands in for another) and `GIT_GRAFT_FILE=/dev/null` (no
/// `info/grafts` rewrites a commit's parents), given as the per-run env of every git run of the questions that read
/// or write what is stored (the spec's section 1, rule 9: every question from 31 on, and questions 1, 2 and 14, with
/// the exceptions it names), including their runs through `git_run_no_config`, `git_run_fixed_diff` and
/// `TempIndex::seeded`, so the ids, trees, parents and contents they read or write are the stored ones.
/// `GIT_ADVICE=0` comes with them: with `GIT_GRAFT_FILE` set, git 2.56 prints its graft-file deprecation hint on
/// stderr, which a Failed message, or an answer read from stderr, would carry. git reads `GIT_ADVICE` (git 2.46, the
/// write floor) from the environment when the hint is printed; `-c advice.graftFileDeprecated=false` is not read in
/// time, since replay reads the graft file before its advice config (measured on git 2.56).
pub(crate) const GIT_ENV_STORED: [(&str, Option<&str>); 3] =
    [("GIT_NO_REPLACE_OBJECTS", Some("1")), ("GIT_GRAFT_FILE", Some("/dev/null")), ("GIT_ADVICE", Some("0"))];
