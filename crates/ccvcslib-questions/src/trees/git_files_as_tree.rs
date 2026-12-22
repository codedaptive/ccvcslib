use ccvcslib_data::{Exclude, GitEnvPolicy, Revision, VcsError};
use ccvcslib_run_api::{GitFiles, GitLimit, GitRequest, GitRun, reply_bytes};
use ccvcslib_text::{GIT_ENV_STORED, GIT_READ_CONFIG, check_full_revision_id, exclude_pathspec};
use crate::{TempIndex, is_partial_copy, mark_outside_cone, reply_tree_id};
use std::collections::HashSet;
use std::path::Path;

pub fn git_files_as_tree(
    run: &impl GitRun,
    files: &impl GitFiles,
    policy: GitEnvPolicy,
    dir: &Path,
    base: &Revision,
    excludes: &[Exclude],
) -> Result<Revision, VcsError> {
    check_full_revision_id(base)?;
    let pathspecs = excludes.iter().map(exclude_pathspec).collect::<Result<Vec<_>, _>>()?;
    check_top(run, policy, dir)?;
    let temp = TempIndex::make(files)?;
    let add_env = [GIT_ENV_STORED.as_slice(), &temp.env()].concat();
    let env = [add_env.as_slice(), &[("GIT_LITERAL_PATHSPECS", Some("1"))]].concat();
    let invoke = |args: &[&str], env: &[(&str, Option<&str>)], limit| {
        run.reply(&GitRequest::new(dir, args, policy, env, None, limit))
    };
    reply_bytes(invoke(&["read-tree", "--end-of-options", &base.0], &env, GitLimit::BoundedWrite)?)?;
    let marked = if is_partial_copy(run, policy, dir, &env, &[], GitLimit::Bounded)? {
        mark_outside_cone(run, files, policy, dir, &env, &[], GitLimit::Bounded, false)?
    } else {
        Vec::new()
    };
    let kept = if marked.is_empty() {
        Vec::new()
    } else {
        let args = [GIT_READ_CONFIG.as_slice(), &["ls-files", "-s", "-z"]].concat();
        marked_records(&marked, &reply_bytes(invoke(&args, &env, GitLimit::Bounded)?)?)
    };
    let add = [&["add", "--sparse", "-A", "--", "."][..], &pathspecs.iter().map(String::as_str).collect::<Vec<_>>()]
        .concat();
    reply_bytes(invoke(&add, &add_env, GitLimit::Unlimited)?)?;
    if !kept.is_empty() {
        let args = ["update-index", "-z", "--index-info"];
        reply_bytes(run.reply(&GitRequest::new(dir, &args, policy, &env, Some(&kept), GitLimit::BoundedWrite))?)?;
    }
    reply_tree_id(invoke(&["write-tree"], &env, GitLimit::BoundedWrite)?)
}

fn marked_records(marked: &[u8], records: &[u8]) -> Vec<u8> {
    let paths: HashSet<&[u8]> = marked.split(|b| *b == 0).filter(|path| !path.is_empty()).collect();
    let mut kept = Vec::new();
    for record in records.split(|b| *b == 0) {
        if record.splitn(2, |b| *b == b'\t').nth(1).is_some_and(|path| paths.contains(path)) {
            kept.extend_from_slice(record);
            kept.push(0);
        }
    }
    kept
}

fn check_top(run: &impl GitRun, policy: GitEnvPolicy, dir: &Path) -> Result<(), VcsError> {
    let args = [GIT_READ_CONFIG.as_slice(), &["rev-parse", "--show-prefix"]].concat();
    let prefix = reply_bytes(run.reply(&GitRequest::new(dir, &args, policy, &GIT_ENV_STORED, None, GitLimit::Bounded))?)?;
    match prefix.as_slice() {
        b"" | b"\n" => Ok(()),
        _ => Err(VcsError::Failed("not the top of a working copy".into())),
    }
}
