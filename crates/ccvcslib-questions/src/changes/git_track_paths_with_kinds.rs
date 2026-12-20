use ccvcslib_data::{GitEnvPolicy, IndexRecord, RevisionEntryKind, VcsError};
use ccvcslib_run_api::{GitLimit, GitLockPathsRequest, GitRun, reply_bytes};
use ccvcslib_text::{GIT_ENV_STORED, GIT_READ_CONFIG, mode_of, parse_index_records};
use crate::git_request;
use std::{collections::HashMap, path::Path};

pub fn git_track_paths_with_kinds(
    run: &impl GitRun,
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
    let locks = run.lock_paths(&GitLockPathsRequest {
        policy,
        dir: dir.to_path_buf(),
        index: true,
        refs: vec![],
        shallow: false,
        config: false,
        config_worktree: false,
        control: None,
    })?;
    let add = git_request(
        dir,
        &[
            "-c", "core.autocrlf=false", "--literal-pathspecs", "add", "-f", "--pathspec-from-file=-",
            "--pathspec-file-nul",
        ],
        policy,
        &GIT_ENV_STORED,
        Some(names.as_bytes()),
        GitLimit::Unlimited,
    );
    let (reply, _) = run.locks_left_after(&locks, || run.reply(&add));
    reply_bytes(reply?)?;
    let show_prefix = [GIT_READ_CONFIG.as_slice(), &["rev-parse", "--show-prefix"]].concat();
    let mut prefix =
        reply_bytes(run.reply(&git_request(dir, &show_prefix, policy, &GIT_ENV_STORED, None, GitLimit::Bounded))?)?;
    if prefix.last() == Some(&b'\n') {
        prefix.pop();
    }
    let listing = [GIT_READ_CONFIG.as_slice(), &["ls-files", "-s", "-z"]].concat();
    let list = git_request(dir, &listing, policy, &GIT_ENV_STORED, None, GitLimit::Unlimited);
    let records = parse_index_records(&reply_bytes(run.reply(&list)?)?)?;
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
    let index_info = ["update-index", "-z", "--index-info"];
    let write = git_request(dir, &index_info, policy, &GIT_ENV_STORED, Some(&input), GitLimit::Unlimited);
    let (reply, _) = run.locks_left_after(&locks, || run.reply(&write));
    reply_bytes(reply?).map(drop)
}
