use ccvcslib_run_api::{reply_bytes, GitFiles, GitLimit, GitRequest, GitRun};
use ccvcslib_text::GIT_ENV_STORED;
use crate::git_top_level;
use ccvcslib_text::is_revision_id;
use ccvcslib_data::{GitEnvPolicy, Revision, VcsError};
use std::path::Path;

pub fn git_copy_repository_at(
    run: &impl GitRun,
    files: &impl GitFiles,
    policy: GitEnvPolicy,
    dir: &Path,
    revision: &Revision,
    into: &Path,
) -> Result<(), VcsError> {
    if !is_revision_id(&revision.0) {
        return Err(VcsError::Failed("not a revision id".into()));
    }
    let into = files.absolute(into).map_err(|err| VcsError::Failed(format!("{}: {err}", into.display()).into()))?;
    if files.kind(&into, false).is_ok() {
        return Err(VcsError::Failed(format!("{} already exists", into.display()).into()));
    }
    let Some(parent) = into.parent() else {
        return Err(VcsError::Failed(format!("{} has no parent folder", into.display()).into()));
    };
    let Some(target) = into.to_str() else {
        return Err(VcsError::Failed(format!("{} is not valid UTF-8", into.display()).into()));
    };
    let top = git_top_level(run, policy, dir, &[])?;
    let clone = [
        "-c",
        "protocol.file.allow=always",
        "clone",
        "--quiet",
        "--no-checkout",
        "--no-hardlinks",
        "--",
        &top.to_string_lossy(),
        target,
    ];
    let request = GitRequest::new(parent, &clone, policy, &GIT_ENV_STORED, None, GitLimit::Unlimited);
    reply_bytes(run.reply(&request)?)?;
    let checkout =
        ["-c", "core.autocrlf=false", "-c", "advice.detachedHead=false", "checkout", "--quiet", "--detach", &revision.0];
    let request = GitRequest::new(&into, &checkout, policy, &GIT_ENV_STORED, None, GitLimit::Unlimited);
    reply_bytes(run.reply(&request)?).map(drop)
}
