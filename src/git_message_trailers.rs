//! `git_message_trailers`: a message's trailers by git's rules, read with no repository and no configuration file.
//!
//! No sibling unit tests: it runs git, which a unit test may not, and refuses nothing before the run; its parse is
//! `parse_trailers` (tested in `src/parse_trailers_tests.rs`) and its ZIT is `message_trailers` in
//! `tests/vcs/git_vcs_tree_and_misc_reads.rs`.

use super::git_read_env::GIT_READ_ENV;
use super::git_run_no_config::git_run_no_config;
use super::parse_trailers::parse_trailers;
use super::reply_bytes::reply_bytes;
use super::{GitEnvPolicy, VcsError};

/// `git interpret-trailers --parse --no-divider` with `message` on stdin, run through `git_run_no_config` (no
/// repository, no configuration file) and read by `parse_trailers`: the trailers in order, folded values unfolded,
/// and `--no-divider` keeps a `---` line from ending the message. git's own failure is Failed with its exit code; a
/// run folder that cannot be made is Failed before git runs.
pub(crate) fn git_message_trailers(policy: GitEnvPolicy, message: &str) -> Result<Vec<(String, String)>, VcsError> {
    let args = ["interpret-trailers", "--parse", "--no-divider"];
    parse_trailers(&reply_bytes(git_run_no_config(policy, &args, Some(message.as_bytes()), &GIT_READ_ENV)?)?)
}
