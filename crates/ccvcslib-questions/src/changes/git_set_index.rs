use ccvcslib_run_api::{GitFiles, GitRun};
use ccvcslib_text::check_full_revision_id;
use ccvcslib_text::GIT_ENV_STORED;
use crate::git_set_index_file;
use ccvcslib_data::{GitEnvPolicy, Revision, VcsError};
use std::path::Path;

pub fn git_set_index(
    run: &impl GitRun,
    files: &impl GitFiles,
    policy: GitEnvPolicy,
    dir: &Path,
    tree: &Revision,
) -> Result<(), VcsError> {
    check_full_revision_id(tree)?;
    let locks = run.lock_paths(&crate::git_lock_request(policy, dir, true, &[], false, false, false))?;
    run.locks_left_after(&locks, || git_set_index_file(run, files, policy, dir, tree, &GIT_ENV_STORED, &[])).0
}
