//! `git_write_blob`: one blob object written from bytes exactly as given; no ref or index moves.
//!
//! No sibling unit tests: nothing it does runs without git; its ZITs are `write_blob_*` in
//! `tests/vcs/git_vcs_object_writes.rs`.

use ccvcslib_text::GIT_ENV_STORED;
use ccvcslib_run_api::GitLimit;
use ccvcslib_git_run::git_run_with_input;
use ccvcslib_text::is_full_revision_id;
use ccvcslib_run_api::reply_line;
use ccvcslib_data::{GitEnvPolicy, Revision, VcsError};
use std::path::Path;

/// Stores `bytes` as a blob in `dir`'s repository and answers its id; empty bytes store the empty blob. One bounded
/// run of `git hash-object -w --no-filters --stdin` with the bytes on stdin and `GIT_ENV_STORED`: `--no-filters`
/// keeps them exactly as given, with no attribute, filter or line-ending conversion. Nothing is refused before git
/// runs. git's answer must be one full id, else Failed naming what came back; git's own failure is Failed with its
/// exit code, Unavailable when there is no git, Failed when git cannot be started.
pub fn git_write_blob(policy: GitEnvPolicy, dir: &Path, bytes: &[u8]) -> Result<Revision, VcsError> {
    let args = ["hash-object", "-w", "--no-filters", "--stdin"];
    let id = reply_line(git_run_with_input(dir, &args, policy, &GIT_ENV_STORED, Some(bytes), GitLimit::Bounded))?;
    if !is_full_revision_id(&id) {
        return Err(VcsError::Failed(format!("hash-object answered no blob id: {id:?}").into()));
    }
    Ok(Revision(id))
}
