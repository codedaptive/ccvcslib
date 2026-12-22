use crate::read_request;
use ccvcslib_run_api::GitRun;
use ccvcslib_run_api::GitReply;
use ccvcslib_run_api::reply_error;
use ccvcslib_data::{GitEnvPolicy, VcsError};
use std::path::Path;

/// `git check-ref-format <name>` in `dir`: exit 0 is true, exit 1 (malformed) is false; any other reply is the error
/// `reply_error` reads from it. A name not starting with `refs/` is not a full ref name, and one holding a NUL is never
/// a ref name, so both are false without running git; check-ref-format takes no `--end-of-options`, and the `refs/`
/// check is what keeps a name starting with `-` from it. Bounded, with `GIT_READ_CONFIG`
/// (`-c diff.autoRefreshIndex=false`) before the subcommand, `GIT_ENV_STORED` and `GIT_READ_ENV`.
pub fn git_is_valid_ref_name(run: &impl GitRun, policy: GitEnvPolicy, dir: &Path, name: &str) -> Result<bool, VcsError> {
    if !name.starts_with("refs/") || name.contains('\0') {
        return Ok(false);
    }
    let args = ["check-ref-format", name];
    match run.reply(&read_request(dir, &args, policy))? {
        GitReply::Ok(_) => Ok(true),
        GitReply::Exit { status: Some(1), .. } => Ok(false),
        other => Err(reply_error(other)),
    }
}
