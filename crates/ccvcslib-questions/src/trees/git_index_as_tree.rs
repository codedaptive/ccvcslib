use ccvcslib_data::{GitEnvPolicy, IndexTreeOutcome, VcsError};
use ccvcslib_run_api::{GitFiles, GitLimit, GitReply, GitRequest, GitRun, reply_bytes, reply_error, reply_utf8_line};
use ccvcslib_text::{GIT_ENV_STORED, GIT_READ_CONFIG, read_unmerged_paths};
use crate::{TempIndex, reply_tree_id};
use std::path::Path;

pub fn git_index_as_tree(
    run: &impl GitRun,
    files: &impl GitFiles,
    policy: GitEnvPolicy,
    dir: &Path,
) -> Result<IndexTreeOutcome, VcsError> {
    let temp = TempIndex::seeded(run, files, policy, dir, &[])?;
    let env = [GIT_ENV_STORED.as_slice(), &temp.env()].concat();
    let reply = run.reply(&GitRequest::new(dir, &["write-tree"], policy, &env, None, GitLimit::BoundedWrite))?;
    if matches!(reply, GitReply::Exit { signal: None, .. }) {
        return match list_unmerged(run, policy, dir, &env).map(|listing| read_unmerged_paths(&listing)) {
            Ok(Ok(paths)) if !paths.is_empty() => Ok(IndexTreeOutcome::Unmerged(paths)),
            Ok(Err(bad_record)) => Err(bad_record),
            _ => Err(reply_error(reply)),
        };
    }
    Ok(IndexTreeOutcome::Tree(reply_tree_id(reply)?))
}

fn list_unmerged(run: &impl GitRun, policy: GitEnvPolicy, dir: &Path, env: &[(&str, Option<&str>)]) -> Result<Vec<u8>, VcsError> {
    let top = [GIT_READ_CONFIG.as_slice(), &["rev-parse", "--show-toplevel"]].concat();
    let top = reply_utf8_line(run.reply(&GitRequest::new(dir, &top, policy, &GIT_ENV_STORED, None, GitLimit::Bounded))?)?;
    let list = [GIT_READ_CONFIG.as_slice(), &["ls-files", "--unmerged", "-z"]].concat();
    reply_bytes(run.reply(&GitRequest::new(Path::new(&top), &list, policy, env, None, GitLimit::Bounded))?)
}
