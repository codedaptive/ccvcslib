//! `git_track_paths_with_kinds`: paths added to the index by their literal names, ignore rules overridden, each then
//! recorded with the mode of the kind its caller names.
//!
//! Its sibling tests cover what it answers before git runs; its parse (`parse_index_records`) has its own; what git
//! records is proved by the integration test in `tests/vcs/git_vcs_runner_writes.rs`.

use super::git_env_stored::GIT_ENV_STORED;
use super::git_limit::GitLimit;
use super::git_read_config::GIT_READ_CONFIG;
use super::git_run_lock_paths::git_run_lock_paths;
use super::git_run_unlimited::git_run_unlimited;
use super::git_run_with_input::git_run_with_input;
use super::index_record::IndexRecord;
use super::locks_left_after::locks_left_after;
use super::mode_of::mode_of;
use super::parse_index_records::parse_index_records;
use super::reply_bytes::reply_bytes;
use super::{GitEnvPolicy, RevisionEntryKind, VcsError};
use std::collections::HashMap;
use std::path::Path;

/// Records paths whose kinds the disk cannot show. Ok without running git when `paths` is empty. Refuses, before git
/// runs, a path containing NUL, since NUL separates the paths git reads, then a path whose kind is Folder, which has no
/// mode to record (`mode_of` answers none). Otherwise four git calls in `dir`: `git -c core.autocrlf=false
/// --literal-pathspecs add -f --pathspec-from-file=- --pathspec-file-nul`, given the paths' names (relative to `dir`)
/// joined by NUL on stdin, so each names only itself (`[id].tsx`, `a*b`) and an ignored path is added too; `git
/// rev-parse --show-prefix` for `dir`'s folder within the working copy; `git ls-files -s -z` with no pathspec, which
/// lists the index entries under `dir` with paths relative to it, so they match the caller's names; then `git
/// update-index -z --index-info`, given `<mode> SP <object> TAB <prefix><name> NUL` for every path, its mode the kind's
/// (File 100644, ExecutableFile 100755, Link 120000, NestedRepository 160000) and its object the one the listing shows,
/// whatever `core.fileMode` and `core.symlinks` made `add` record. `--index-info` reads its paths from the top of the
/// working copy, not from the folder git runs in, so each name gets the prefix; and `ls-files` reads no pathspec file,
/// so the listing is the whole of `dir`'s subtree rather than only the names. A git failure is Failed with git's words.
/// Failed before the index write when a path is not in the listing, when the index holds a gitlink and the kind is not
/// NestedRepository, or when the kind is NestedRepository and the index entry is not a gitlink; the add has already
/// run, so every path stays in the index as `git add` recorded it. The prefix read is bounded; the add, the listing and
/// the write run with no time limit. Every run has `GIT_ENV_STORED`; the prefix read and the listing, the write's own
/// reads, also have `GIT_READ_CONFIG` before the subcommand. Every run is a write's, so none sets `GIT_READ_ENV`. An
/// armed call reads its lock paths first, after the refusals: one more run.
/// Lock paths: dir's own index.lock (`git_run_lock_paths`), named by `locks_left_after` for the add and the index
/// write when the call is stopped.
pub(crate) fn git_track_paths_with_kinds(
    policy: GitEnvPolicy,
    dir: &Path,
    paths: &[(String, RevisionEntryKind)],
) -> Result<(), VcsError> {
    if paths.is_empty() {
        return Ok(());
    }
    if let Some((path, _)) = paths.iter().find(|(path, _)| path.contains('\0')) {
        return Err(VcsError::Failed(format!("path contains NUL: {path:?}").into()));
    }
    let modes = paths
        .iter()
        .map(|(name, kind)| {
            mode_of(*kind).ok_or_else(|| VcsError::Failed(format!("{name:?} cannot be recorded as Folder").into()))
        })
        .collect::<Result<Vec<_>, _>>()?;
    let names = paths.iter().map(|(name, _)| name.as_str()).collect::<Vec<_>>().join("\0");
    let locks = git_run_lock_paths(policy, dir, true, &[], false, false)?;
    reply_bytes(locks_left_after(&locks, || {
        git_run_with_input(
            dir,
            &[
                "-c", "core.autocrlf=false", "--literal-pathspecs", "add", "-f", "--pathspec-from-file=-",
                "--pathspec-file-nul",
            ],
            policy,
            &GIT_ENV_STORED,
            Some(names.as_bytes()),
            GitLimit::Unlimited,
        )
    }))?;
    let show_prefix = [GIT_READ_CONFIG.as_slice(), &["rev-parse", "--show-prefix"]].concat();
    let mut prefix =
        reply_bytes(git_run_with_input(dir, &show_prefix, policy, &GIT_ENV_STORED, None, GitLimit::Bounded))?;
    if prefix.last() == Some(&b'\n') {
        prefix.pop();
    }
    let listing = [GIT_READ_CONFIG.as_slice(), &["ls-files", "-s", "-z"]].concat();
    let records = parse_index_records(&reply_bytes(git_run_unlimited(dir, &listing, policy))?)?;
    // Each path's first record; after the add every listed name is merged, so it has one.
    let mut listed: HashMap<&[u8], &IndexRecord> = HashMap::new();
    for record in &records {
        listed.entry(record.path.as_slice()).or_insert(record);
    }
    let mut input = Vec::new();
    for ((name, kind), mode) in paths.iter().zip(modes) {
        let record = listed
            .get(name.as_bytes())
            .ok_or_else(|| VcsError::Failed(format!("{name:?} is not in the index after it was added").into()))?;
        if (record.mode == "160000") != (*kind == RevisionEntryKind::NestedRepository) {
            return Err(VcsError::Failed(
                format!("{name:?} is recorded with mode {} and cannot be recorded as {kind:?}", record.mode).into(),
            ));
        }
        input.extend_from_slice(format!("{mode} {}\t", record.object).as_bytes());
        input.extend_from_slice(&prefix);
        input.extend_from_slice(name.as_bytes());
        input.push(0);
    }
    reply_bytes(locks_left_after(&locks, || {
        let index_info = ["update-index", "-z", "--index-info"];
        git_run_with_input(dir, &index_info, policy, &GIT_ENV_STORED, Some(&input), GitLimit::Unlimited)
    }))
    .map(drop)
}
