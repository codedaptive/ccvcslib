//! `git_stored_contents`: the bytes of stored objects named by id.

use super::git_env_stored::GIT_ENV_STORED;
use super::git_limit::GitLimit;
use super::git_read_config::GIT_READ_CONFIG;
use super::git_read_env::GIT_READ_ENV;
use super::git_run_with_input::git_run_with_input;
use super::is_revision_id::is_revision_id;
use super::parse_object_batch::parse_object_batch;
use super::reply_bytes::reply_bytes;
use super::{GitEnvPolicy, VcsError};
use std::path::Path;

/// The contents of the objects `ids` names, in that order, from one `git cat-file --batch` in `dir` that reads the ids
/// on its stdin one per line, read by `parse_object_batch`. No ids runs nothing. Every id must be an object id
/// (`is_revision_id`), checked before git runs, so none can reach git as a revision expression. No time limit
/// (`GitLimit::Unlimited`): how many bytes it reads is the caller's. With `GIT_READ_CONFIG` before `cat-file`, as every
/// read runs; `GIT_ENV_STORED`, so each object's bytes are the stored ones, never a replace ref's; and `GIT_READ_ENV`,
/// so in a partial clone an absent object is not fetched: git prints `<id> missing` for it, as for an id with no
/// object, and the answer is Failed. Tensile's receipts read stored files' bytes through it.
pub(crate) fn git_stored_contents(policy: GitEnvPolicy, dir: &Path, ids: &[String]) -> Result<Vec<Vec<u8>>, VcsError> {
    if ids.is_empty() {
        return Ok(Vec::new());
    }
    if !ids.iter().all(|id| is_revision_id(id)) {
        return Err(VcsError::Failed("not a revision id".into()));
    }
    let input: Vec<u8> = ids.iter().flat_map(|id| [id.as_bytes(), b"\n"]).flatten().copied().collect();
    let args = [GIT_READ_CONFIG.as_slice(), &["cat-file", "--batch"]].concat();
    let env = [GIT_ENV_STORED.as_slice(), &GIT_READ_ENV].concat();
    let reply = git_run_with_input(dir, &args, policy, &env, Some(&input), GitLimit::Unlimited);
    parse_object_batch(&reply_bytes(reply)?, ids.len())
}
