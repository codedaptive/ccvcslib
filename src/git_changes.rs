//! `git_changes`: the paths changed below a folder since a starting point, and their zero-context patch.

use super::git_env_stored::GIT_ENV_STORED;
use super::git_limit::GitLimit;
use super::git_read_env::GIT_READ_ENV;
use super::git_resolve_revision::git_resolve_revision;
use super::git_run_with_input::git_run_with_input;
use super::is_revision_id::is_revision_id;
use super::parse_changes_status::parse_changes_status;
use super::reply_text::reply_text;
use super::temp_index::TempIndex;
use super::{Changes, ChangesSince, GitEnvPolicy, VcsError};
use std::path::Path;

/// The fork's `diffFiles` (4fdda779 src/extensions/queries/blast/diff.ts:215-246) over the range `since` names, with
/// `core.quotePath=false` as the fork's runner sets it. `Revision(id)` diffs `id` against the working tree; the id
/// must pass `is_revision_id` (Failed otherwise, before git runs) so it cannot reach git as an option or a revision
/// expression. `LastRevision` diffs `HEAD~1...HEAD` (fork :192) and is None when `HEAD~1` names no commit. The fork
/// reads any failure of that pass as an empty set; here only the missing parent is None, other failures are Err.
///
/// A status pass (`diff --name-status --find-renames --relative -z`) read by `parse_changes_status`, whose failure is
/// Err; no paths is an empty patch with no second pass, as the fork runs none. Then a patch pass: its text, or None
/// when that pass alone fails. Both run with `--relative` from `dir`: paths are relative to `dir` and changes outside
/// it are left out; a file renamed into `dir` from outside comes back as added, one renamed out as deleted.
///
/// `Revision` compares against the working tree, so git refreshes its index on the way and can write the working copy's
/// `.git/index` under its lock, and a writer beside this read can then fail on that lock. Its two passes run instead
/// against one copy of that index per call (`TempIndex::seeded`, made after the id check, removed on every return),
/// which the refresh writes; the real `.git/index` file is never written. The copy is written whole, even with a split
/// index, so nothing is added to the git dir and the real index and its shared bases stay unchanged. Seeding's
/// failure is Err. `LastRevision` compares two commits, not the working tree, and runs with no copy. Both passes run
/// with `GIT_ENV_STORED` and without `GIT_READ_CONFIG`: git's refresh of the copy is what leaves out a file whose stat
/// data alone changed, which with `diff.autoRefreshIndex` off git would list as changed.
pub(crate) fn git_changes(policy: GitEnvPolicy, dir: &Path, since: &ChangesSince) -> Result<Option<Changes>, VcsError> {
    let (range, temp) = match since {
        ChangesSince::Revision(id) if is_revision_id(&id.0) => {
            (id.0.as_str(), Some(TempIndex::seeded(policy, dir, &GIT_READ_ENV)?))
        }
        ChangesSince::Revision(_) => return Err(VcsError::Failed("not a revision id".into())),
        ChangesSince::LastRevision => match git_resolve_revision(policy, dir, "HEAD~1")? {
            Some(_) => ("HEAD~1...HEAD", None),
            None => return Ok(None),
        },
    };
    let env: Vec<_> = temp.iter().flat_map(TempIndex::env).chain(GIT_ENV_STORED).chain(GIT_READ_ENV).collect();
    let run = |args: &[&str]| git_run_with_input(dir, args, policy, &env, None, GitLimit::Bounded);
    let status =
        ["-c", "core.quotePath=false", "diff", "--name-status", "--find-renames", "--relative", "-z", range, "--"];
    let paths = parse_changes_status(&reply_text(run(&status))?);
    if paths.is_empty() {
        return Ok(Some(Changes { paths, patch: Some(String::new()) }));
    }
    let patch = [
        "-c",
        "core.quotePath=false",
        "diff",
        "--unified=0",
        // `diff.interHunkContext` would merge nearby hunks with unchanged lines between them, widening the ranges
        // past the edit.
        "--inter-hunk-context=0",
        "--no-color",
        "--no-ext-diff",
        // A textconv filter rewrites the text git compares, so its line numbers need not be the file's.
        "--no-textconv",
        "--find-renames",
        "--relative",
        // `diff.mnemonicPrefix`, `diff.noprefix` and `diff.srcPrefix`/`dstPrefix` change the `---`/`+++` headers;
        // readers of the patch expect exactly `b/` on `+++`.
        "--src-prefix=a/",
        "--dst-prefix=b/",
        range,
        "--",
    ];
    Ok(Some(Changes { paths, patch: reply_text(run(&patch)).ok() }))
}
