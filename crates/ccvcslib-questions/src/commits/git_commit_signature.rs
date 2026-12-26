use ccvcslib_run_api::GitRun;
use ccvcslib_text::check_full_revision_id;
use ccvcslib_text::commit_object;
use ccvcslib_text::exit_signal;
use ccvcslib_text::GIT_ENV_STORED;
use ccvcslib_run_api::{GitLimit, GitRequest};
use ccvcslib_text::GIT_READ_CONFIG;
use ccvcslib_text::GIT_READ_ENV;
use ccvcslib_run_api::GitReply;
use ccvcslib_text::has_signature_header;
use ccvcslib_text::masked_args;
use ccvcslib_text::parse_commit_signature;
use ccvcslib_run_api::reply_bytes;
use ccvcslib_run_api::reply_error;
use ccvcslib_data::{CommitSignature, GitEnvPolicy, Revision, VcsError};
use std::path::Path;

pub fn git_commit_signature(
    run: &impl GitRun,
    policy: GitEnvPolicy,
    dir: &Path,
    commit: &Revision,
) -> Result<CommitSignature, VcsError> {
    check_full_revision_id(commit)?;
    let env = [GIT_ENV_STORED.as_slice(), &GIT_READ_ENV].concat();
    let input = format!("{}\n", commit.0);
    let batch_args = [GIT_READ_CONFIG.as_slice(), &["cat-file", "--batch"]].concat();
    let reply = run.reply(&GitRequest::new(dir, &batch_args, policy, &env, Some(input.as_bytes()), GitLimit::Bounded))?;
    let batch = reply_bytes(reply)?;
    let object = commit_object(&batch, commit)?;
    let log = [
        "log",
        "-1",
        "--no-walk",
        "--no-show-signature",
        "--format=%G?%x00%GS%x00%GK",
        "--end-of-options",
        &commit.0,
        "--",
    ];
    let args = [GIT_READ_CONFIG.as_slice(), &log].concat();
    let output = run.output(&GitRequest::new(dir, &args, policy, &env, None, GitLimit::Bounded))?;
    let stderr = String::from_utf8_lossy(&output.stderr).into_owned();
    if !output.status.success() {
        let (status, signal) = (output.status.code(), exit_signal(&output.status));
        return Err(reply_error(GitReply::Exit { status, stderr, args: masked_args(&args), signal }));
    }
    parse_commit_signature(&output.stdout, &stderr, || has_signature_header(object))
}
