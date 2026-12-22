use ccvcslib_data::{GitEnvPolicy, VcsError};
use ccvcslib_run_api::{reply_bytes, GitLimit, GitRequest, GitRun};
use ccvcslib_text::{check_cone_paths, GIT_ENV_STORED};
use std::path::Path;

pub fn git_add_paths(
    run: &impl GitRun,
    policy: GitEnvPolicy,
    dir: &Path,
    paths: &[String],
) -> Result<(), VcsError> {
    check_cone_paths(paths)?;
    let locks = run.lock_paths(&crate::git_lock_request(policy, dir, true, &[], false, false, false))?;
    let env: Vec<_> = std::iter::once(("GIT_LITERAL_PATHSPECS", Some("1"))).chain(GIT_ENV_STORED).collect();
    let args = ["sparse-checkout", "add", "--"].into_iter().chain(paths.iter().map(String::as_str)).collect::<Vec<_>>();
    let (reply, _) = run.locks_left_after(&locks, || {
        run.reply(&GitRequest::new(dir, &args, policy, &env, None, GitLimit::Unlimited))
    });
    reply_bytes(reply?).map(drop)
}
