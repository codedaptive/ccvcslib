use crate::{read_request, staged_listing};
use ccvcslib_data::{GitEnvPolicy, VcsError, WorkingCopyFiles};
use ccvcslib_run_api::{reply_text, GitFiles, GitRun};
use ccvcslib_text::parse_staged_entries;
use std::path::Path;

pub fn git_files(
    run: &impl GitRun,
    files: &impl GitFiles,
    policy: GitEnvPolicy,
    dir: &Path,
) -> Result<WorkingCopyFiles, VcsError> {
    let mut listing = WorkingCopyFiles::default();
    for (path, is_gitlink, is_skip_worktree) in parse_staged_entries(&staged_listing(run, policy, dir)?) {
        if is_gitlink {
            listing.nested.push(path);
        } else if !is_skip_worktree || files.exists(&dir.join(&path)) {
            listing.tracked.push(path);
        }
    }
    let untracked = reply_text(run.reply(&read_request(
        dir, &["ls-files", "-z", "-o", "--exclude-standard"], policy,
    ))?)?;
    listing.untracked = untracked.split('\0').filter(|rel| !rel.is_empty()).map(str::to_string).collect();
    Ok(listing)
}
