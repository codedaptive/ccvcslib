use ccvcslib_run_api::{reply_bytes, GitFiles, GitLimit, GitRequest, GitRun};
use ccvcslib_text::GIT_ENV_STORED;
use ccvcslib_data::{GitEnvPolicy, VcsError};
use std::path::Path;

pub fn git_remove_working_copy(
    run: &impl GitRun,
    files: &impl GitFiles,
    policy: GitEnvPolicy,
    dir: &Path,
    copy: &Path,
    even_with_changes: bool,
) -> Result<(), VcsError> {
    let copy = files.absolute(copy).map_err(|err| VcsError::Failed(format!("{}: {err}", copy.display()).into()))?;
    let Some(target) = copy.to_str() else {
        return Err(VcsError::Failed(format!("{} is not valid UTF-8", copy.display()).into()));
    };
    let force: &[&str] = if even_with_changes { &["--force"] } else { &[] };
    let args = [&["worktree", "remove"], force, &["--", target]].concat();
    let request = GitRequest::new(dir, &args, policy, &GIT_ENV_STORED, None, GitLimit::Unlimited);
    reply_bytes(run.reply(&request)?).map(drop)
}
