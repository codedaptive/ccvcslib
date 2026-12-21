use ccvcslib_data::{GitEnvPolicy, VcsError};
use ccvcslib_run_api::{reply_bytes, reply_utf8_line, GitFiles, GitLimit, GitRequest, GitRun};
use ccvcslib_text::{check_cone_paths, GIT_ENV_STORED, GIT_READ_CONFIG};
use std::path::Path;

pub fn git_choose_paths(
    run: &impl GitRun,
    files: &impl GitFiles,
    policy: GitEnvPolicy,
    dir: &Path,
    paths: &[String],
) -> Result<(), VcsError> {
    check_cone_paths(paths)?;
    let locks = run.lock_paths(&crate::git_lock_request(policy, dir, true, &[], false, false, false))?;
    let env: Vec<_> = std::iter::once(("GIT_LITERAL_PATHSPECS", Some("1"))).chain(GIT_ENV_STORED).collect();
    let reply = |args: &[&str]| run.reply(&GitRequest::new(dir, args, policy, &env, None, GitLimit::Unlimited));
    let names = paths.iter().map(String::as_str);
    let set = ["sparse-checkout", "set", "--cone", "--"].into_iter().chain(names).collect::<Vec<_>>();
    reply_bytes(run.locks_left_after(&locks, || reply(&set)).0?)?;
    let index = reply_utf8_line(reply(&[GIT_READ_CONFIG.as_slice(), &["rev-parse", "--git-path", "index"]].concat())?)?;
    if files.exists(&dir.join(index)) {
        return Ok(());
    }
    reply_bytes(run.locks_left_after(&locks, || reply(&["read-tree", "-m", "-u", "HEAD"])).0?).map(drop)
}
