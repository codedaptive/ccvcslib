use crate::read_request;
use ccvcslib_data::{GitEnvPolicy, VcsError};
use ccvcslib_run_api::{reply_bytes, GitReply, GitRun};
use std::path::Path;

pub(crate) fn git_lineage_config(run: &impl GitRun, policy: GitEnvPolicy, dir: &Path) -> Result<Vec<u8>, VcsError> {
    let pattern = r"^(branch\..*\.(ccvcslibparent|remote|merge)|ccvcslib\.trunk)$";
    let args = ["config", "-z", "--get-regexp", pattern];
    match run.reply(&read_request(dir, &args, policy))? {
        GitReply::Exit { status: Some(1), stderr, .. } if stderr.is_empty() => Ok(Vec::new()),
        other => reply_bytes(other),
    }
}
