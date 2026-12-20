//! `git_message_trailers`: a message's trailers by git's rules, read with no repository and no configuration file.
//!
//! No sibling unit tests: it runs git, which a unit test may not, and refuses nothing before the run; its parse is
//! `tests/vcs/git_vcs_tree_and_misc_reads.rs`.

use ccvcslib_text::GIT_READ_ENV;
use ccvcslib_git_run::git_run_no_config;
use ccvcslib_text::parse_trailers;
use ccvcslib_run_api::reply_bytes;
use ccvcslib_data::{GitEnvPolicy, VcsError};

/// `git interpret-trailers --parse --no-divider` with `message` on stdin, run through `git_run_no_config` (no
/// repository, no configuration file) and read by `parse_trailers`: the trailers in order, folded values unfolded,
/// and `--no-divider` keeps a `---` line from ending the message. git's own failure is Failed with its exit code; a
/// run folder that cannot be made is Failed before git runs.
pub fn git_message_trailers(policy: GitEnvPolicy, message: &str) -> Result<Vec<(String, String)>, VcsError> {
    let args = ["interpret-trailers", "--parse", "--no-divider"];
    parse_trailers(&reply_bytes(git_run_no_config(policy, &args, Some(message.as_bytes()), &GIT_READ_ENV)?)?)
}
