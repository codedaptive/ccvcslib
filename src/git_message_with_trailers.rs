//! `git_message_with_trailers`: a message with trailers added by git's rules, run with no repository and no
//! configuration file.
//! Its refusals before git runs are covered by git_message_with_trailers_tests.rs; git's formatting by
//! tests/vcs/git_vcs_object_writes.rs.

use super::git_run_no_config::git_run_no_config;
use super::reply_text::reply_text;
use super::{GitEnvPolicy, VcsError};

/// `git interpret-trailers --no-divider --trailer=<key>=<value>...` with `message` on stdin, run through
/// `git_run_no_config` (no repository, no configuration file), answering git's stdout untrimmed; with no trailers git
/// still runs and the answer is the message as git formats it. `--no-divider` keeps a `---` line from ending the
/// message, as question 48 reads it. Refused before git runs (Failed, no exit status): a message holding NUL; a key
/// that is empty, starts with `-`, or holds `:`, `=`, a line break or NUL (git splits `--trailer` at the first `:` or
/// `=`, so such a key would not be the one given); a value holding a line break or NUL. git's own failure is Failed
/// with its exit code; a run folder that cannot be made is Failed before git runs.
pub(crate) fn git_message_with_trailers(
    policy: GitEnvPolicy,
    message: &str,
    trailers: &[(String, String)],
) -> Result<String, VcsError> {
    if message.contains('\0') {
        return Err(VcsError::Failed("message contains NUL".into()));
    }
    for (key, value) in trailers {
        if key.is_empty() || key.starts_with('-') || key.contains([':', '=', '\n', '\r', '\0']) {
            return Err(VcsError::Failed(format!("trailer key cannot be used: {key:?}").into()));
        }
        if value.contains(['\n', '\r', '\0']) {
            return Err(VcsError::Failed(format!("trailer value holds a line break or NUL: {value:?}").into()));
        }
    }
    let options: Vec<String> = trailers.iter().map(|(key, value)| format!("--trailer={key}={value}")).collect();
    let mut args = vec!["interpret-trailers", "--no-divider"];
    args.extend(options.iter().map(String::as_str));
    reply_text(git_run_no_config(policy, &args, Some(message.as_bytes()), &[])?)
}
