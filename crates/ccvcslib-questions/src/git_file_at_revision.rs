//! `git_file_at_revision`: a file's text at a commit.

use ccvcslib_text::file_at_revision_reply;
use super::git_file_bytes_at_revision::git_file_bytes_at_revision;
use ccvcslib_data::{GitEnvPolicy, Revision, VcsError};
use std::path::Path;

/// `git_file_bytes_at_revision` (its revision-id check, option-like path and `show` command), the bytes then read
/// as text by `file_at_revision_reply`. The fork's pre-image read
/// (4fdda779 src/extensions/queries/orphans/index.ts:103).
pub fn git_file_at_revision(
    policy: GitEnvPolicy,
    dir: &Path,
    revision: &Revision,
    path: &str,
) -> Result<Option<String>, VcsError> {
    git_file_bytes_at_revision(policy, dir, revision, path)?.map(file_at_revision_reply).transpose()
}
