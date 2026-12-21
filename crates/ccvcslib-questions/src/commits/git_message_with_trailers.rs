use ccvcslib_run_api::GitRun;
use crate::git_request;
use ccvcslib_run_api::GitLimit;
use std::path::Path;
use ccvcslib_run_api::reply_text;
use ccvcslib_data::{GitEnvPolicy, VcsError};

/// `git interpret-trailers --no-divider --trailer=<key>=<value>...` with `message` on stdin, run through
/// `GitRun::no_config` (no repository, no configuration file), answering git's stdout untrimmed; with no trailers git
/// still runs and the answer is the message as git formats it. `--no-divider` keeps a `---` line from ending the
/// message, as question 48 reads it. Refused before git runs (Failed, no exit status): a message holding NUL; a key
/// that is empty, starts with `-`, or holds `:`, `=`, a line break or NUL (git splits `--trailer` at the first `:` or
/// `=`, so such a key would not be the one given); a value holding a line break or NUL. git's own failure is Failed
/// with its exit code; a run folder that cannot be made is Failed before git runs.
pub fn git_message_with_trailers(
    run: &impl GitRun,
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
    reply_text(run.no_config(&git_request(Path::new(""), &args, policy, &[], Some(message.as_bytes()), GitLimit::Bounded))?)
}
