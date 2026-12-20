use ccvcslib_run_api::GitRun;
use crate::git_request;
use ccvcslib_run_api::GitLimit;
use std::path::Path;
use ccvcslib_text::GIT_READ_ENV;
use ccvcslib_text::parse_trailers;
use ccvcslib_run_api::reply_bytes;
use ccvcslib_data::{GitEnvPolicy, VcsError};

/// `git interpret-trailers --parse --no-divider` with `message` on stdin, run through `GitRun::no_config` (no
/// repository, no configuration file) and read by `parse_trailers`: the trailers in order, folded values unfolded,
/// and `--no-divider` keeps a `---` line from ending the message. git's own failure is Failed with its exit code; a
/// run folder that cannot be made is Failed before git runs.
pub fn git_message_trailers(run: &impl GitRun, policy: GitEnvPolicy, message: &str) -> Result<Vec<(String, String)>, VcsError> {
    let args = ["interpret-trailers", "--parse", "--no-divider"];
    parse_trailers(&reply_bytes(run.no_config(&git_request(Path::new(""), &args, policy, &GIT_READ_ENV, Some(message.as_bytes()), GitLimit::Bounded))?)?)
}
