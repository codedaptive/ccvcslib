use ccvcslib_run_api::GitRun;
use ccvcslib_run_api::{GitLimit, GitRequest};
use ccvcslib_text::GIT_READ_CONFIG;
use ccvcslib_run_api::GitReply;
use ccvcslib_run_api::reply_bytes;
use ccvcslib_run_api::reply_error;
use ccvcslib_run_api::reply_text;
use ccvcslib_data::{GitEnvPolicy, VcsError, VcsFailure};
use std::path::Path;

const DIFF: [&str; 16] = [
    "-c",
    "core.quotepath=off",
    "-c",
    "diff.suppressBlankEmpty=false",
    "diff",
    "--binary",
    "--no-color",
    "--no-ext-diff",
    "--no-textconv",
    "--no-renames",
    "--diff-algorithm=myers",
    "--unified=3",
    "--inter-hunk-context=0",
    "--no-indent-heuristic",
    "--src-prefix=a/",
    "--dst-prefix=b/",
];

pub(crate) fn git_tracked_diff(
    run: &impl GitRun,
    policy: GitEnvPolicy,
    dir: &Path,
    env: &[(&str, Option<&str>)],
    pins: &[&str],
) -> Result<Vec<u8>, VcsError> {
    let rev_parse = [GIT_READ_CONFIG.as_slice(), &["rev-parse", "-q", "--verify", "HEAD^{commit}"]].concat();
    let base = match run.reply(&GitRequest::new(dir, &rev_parse, policy, env, None, GitLimit::Bounded))? {
        GitReply::Ok(stdout) => String::from_utf8_lossy(&stdout).trim().to_string(),
        GitReply::Exit { status: Some(1), .. } => {
            let tree = [GIT_READ_CONFIG.as_slice(), &["hash-object", "-t", "tree", "--stdin"]].concat();
            reply_text(run.reply(&GitRequest::new(dir, &tree, policy, env, Some(&[]), GitLimit::Bounded))?)?.trim().to_string()
        }
        GitReply::Exit { status, stderr, args, signal } => {
            return Err(VcsError::Failed({
                let mut value = VcsFailure::new(stderr.trim(), status);
                value.args = args;
                value.signal = signal;
                value
            }))
        }
        other @ (GitReply::Failed(_) | GitReply::NotAWorkingCopy | GitReply::Unavailable) => {
            return Err(reply_error(other))
        }
    };
    let args = [GIT_READ_CONFIG.as_slice(), pins, &DIFF, &[base.as_str()]].concat();
    reply_bytes(run.reply(&GitRequest::new(dir, &args, policy, env, None, GitLimit::Bounded))?)
}
