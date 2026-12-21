use super::PrivateIndex;
use ccvcslib_data::{GitEnvPolicy, VcsError};
use ccvcslib_run_api::{reply_bytes, GitFiles, GitLimit, GitRequest, GitRun};
use ccvcslib_text::{index_env_pairs, with_lock_suffix, GIT_ENV_STORED};
use std::path::Path;

pub(crate) fn git_fill_through_own_index(
    run: &impl GitRun,
    files: &impl GitFiles,
    policy: GitEnvPolicy,
    dir: &Path,
    index: &Path,
) -> Result<(), VcsError> {
    let index = files.absolute(index)
        .map_err(|error| VcsError::Failed(format!("cannot make {} absolute: {error}", index.display()).into()))?;
    let private = PrivateIndex::beside(files, &index);
    let Some(path) = private.path.to_str() else {
        return Err(VcsError::Failed(format!("private index path is not UTF-8: {}", private.path.display()).into()));
    };
    let env = [GIT_ENV_STORED.as_slice(), &index_env_pairs(path)].concat();
    let fill = |args: &[&str]| {
        reply_bytes(run.reply(&GitRequest::new(dir, args, policy, &env, None, GitLimit::Unlimited))?)
    };
    fill(&["read-tree", "--reset", "--no-sparse-checkout", "HEAD"])?;
    fill(&["checkout-index", "-a", "-f", "-u", "--ignore-skip-worktree-bits"])?;
    install(files, &private.path, &index)
}

fn install(files: &impl GitFiles, private: &Path, index: &Path) -> Result<(), VcsError> {
    let lock = with_lock_suffix(index);
    if let Err(error) = files.create_new(&lock) {
        return Err(VcsError::Failed(match error.kind() {
            std::io::ErrorKind::AlreadyExists => format!("{} exists: another git holds the index lock", lock.display()),
            _ => format!("{}: {error}", lock.display()),
        }
        .into()));
    }
    files.rename(private, &lock).and_then(|()| files.rename(&lock, index)).map_err(|error| {
        let _ = files.remove_file(&lock);
        VcsError::Failed(format!("installing {}: {error}", index.display()).into())
    })
}
