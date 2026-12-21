use ccvcslib_data::{CommitHook, GitEnvPolicy, HooksRun, VcsError};
use ccvcslib_run_api::{GitLimit, GitRequest, GitRun};
use ccvcslib_text::run_failure;
use std::path::Path;

pub(crate) fn commit_hook_refusal(
    run: &impl GitRun,
    policy: GitEnvPolicy,
    dir: &Path,
    hook: CommitHook,
    args: &[&str],
    index_env: &[(&str, Option<&str>)],
) -> Result<Option<HooksRun>, VcsError> {
    let output = run.hook(&GitRequest::new(dir, args, policy, index_env, None, GitLimit::Unlimited))?;
    match output.status.code() {
        Some(0) => Ok(None),
        Some(exit) => {
            let text = String::from_utf8_lossy(&output.stdout).into_owned() + &String::from_utf8_lossy(&output.stderr);
            Ok(Some(HooksRun::Refused { hook, exit, output: text }))
        }
        None => Err(run_failure(VcsError::Failed("hook run ended with no exit code".into()), args, &output.status)),
    }
}
