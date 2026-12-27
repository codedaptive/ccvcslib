use crate::trees::git_tree_entry;
use ccvcslib_data::{GitEnvPolicy, Revision, VcsError};
use ccvcslib_run_api::{reply_bytes, GitLimit, GitRequest, GitRun};
use ccvcslib_text::{
    batch_check_record, check_full_revision_id, tree_path_bytes, GIT_ENV_STORED, GIT_READ_CONFIG,
    GIT_READ_ENV,
};
use std::path::Path;

pub fn git_stored_file_size(
    run: &impl GitRun, policy: GitEnvPolicy, dir: &Path, revision: &Revision, path: &Path,
) -> Result<Option<u64>, VcsError> {
    let request = stored_file_request(dir, policy, revision, path)?;
    stored_blob_size(run, policy, dir, revision, path, batch_check_record(&reply_bytes(run.reply(&request)?)?)?)
}

fn stored_file_request(
    dir: &Path, policy: GitEnvPolicy, revision: &Revision, path: &Path,
) -> Result<GitRequest, VcsError> {
    check_full_revision_id(revision)?;
    let input = [revision.0.as_bytes(), b":", tree_path_bytes(path)?, b"\0"].concat();
    let args = [GIT_READ_CONFIG.as_slice(), &["cat-file", "--batch-check", "-Z"]].concat();
    let env = [GIT_ENV_STORED.as_slice(), &GIT_READ_ENV].concat();
    Ok(GitRequest::new(dir, &args, policy, &env, Some(&input), GitLimit::Bounded))
}

fn stored_blob_size(
    run: &impl GitRun, policy: GitEnvPolicy, dir: &Path, revision: &Revision, path: &Path,
    record: Option<(String, u64)>,
) -> Result<Option<u64>, VcsError> {
    use ccvcslib_data::RevisionEntryKind::{ExecutableFile, File, Folder, Link, NestedRepository};
    match record {
        None => match git_tree_entry(run, policy, dir, revision, path)?.map(|entry| entry.kind) {
            Some(File | ExecutableFile | Link) => Err(VcsError::Failed("blob not in store".into())),
            Some(Folder | NestedRepository) => Err(VcsError::Failed("not a file".into())),
            None => Ok(None),
        },
        Some((kind, size)) if kind == "blob" => Ok(Some(size)),
        Some(_) => Err(VcsError::Failed("not a file".into())),
    }
}
