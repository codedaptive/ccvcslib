use super::read_sparse_file::read_sparse_file;
use crate::read_request;
use ccvcslib_data::{GitEnvPolicy, SparsePatterns, VcsError};
use ccvcslib_run_api::{reply_error, GitFiles, GitReply, GitRun};
use ccvcslib_text::read_sparse_patterns;
use std::path::Path;

/// Reads the working copy's full sparse patterns, then its cone setting from git.
pub fn git_sparse_patterns(
    run: &impl GitRun, files: &impl GitFiles, policy: GitEnvPolicy, dir: &Path,
) -> Result<SparsePatterns, VcsError> {
    let patterns = match read_sparse_file(files, dir)? {
        Some((file, bytes)) => read_sparse_patterns(&file, &bytes)?,
        None => Vec::new(),
    };
    let args = ["config", "-z", "--type=bool", "--get", "core.sparseCheckoutCone"];
    let cone = match run.reply(&read_request(dir, &args, policy))? {
        GitReply::Ok(out) => match out.as_slice() {
            b"true\0" => true,
            b"false\0" => false,
            _ => return Err(VcsError::Failed(format!("not a boolean: {:?}", String::from_utf8_lossy(&out)).into())),
        },
        GitReply::Exit { status: Some(1), .. } => false,
        other => return Err(reply_error(other)),
    };
    Ok(SparsePatterns { patterns, cone })
}
