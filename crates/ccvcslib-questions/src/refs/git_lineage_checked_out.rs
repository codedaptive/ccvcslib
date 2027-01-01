use super::{lineage_checkout_metadata, lineage_folder};
use crate::read_request;
use ccvcslib_data::{GitEnvPolicy, Revision, VcsError};
use ccvcslib_run_api::{reply_bytes, GitFiles, GitRun};
use ccvcslib_text::path_from_bytes;
use std::path::Path;

type LineageCheckout = (Option<String>, Option<Revision>);

pub(crate) fn git_lineage_checked_out(
    run: &impl GitRun,
    files: &impl GitFiles,
    policy: GitEnvPolicy,
    dir: &Path,
) -> Result<Option<LineageCheckout>, VcsError> {
    lineage_folder(files, dir)?;
    let git_path = |args: &[&str]| {
        let bytes = reply_bytes(run.reply(&read_request(dir, args, policy))?)?;
        let path = bytes.strip_suffix(b"\n").unwrap_or(&bytes);
        if path.is_empty() {
            return Err(VcsError::Failed("empty answer".into()));
        }
        path_from_bytes(path)
    };
    let root = match git_path(&["rev-parse", "--show-toplevel"]) {
        Err(VcsError::NotAWorkingCopy) => return Ok(None),
        answer => answer?,
    };
    let reply = run.reply(&read_request(dir, &["worktree", "list", "--porcelain", "-z"], policy))?;
    lineage_checkout_metadata(&root, &reply_bytes(reply)?, || {
        let own = git_path(&["rev-parse", "--absolute-git-dir"])?;
        let common = git_path(&["rev-parse", "--path-format=absolute", "--git-common-dir"])?;
        Ok((own == common).then_some(own))
    })
    .map(Some)
}
