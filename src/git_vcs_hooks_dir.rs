//! `GitVcs::hooks_dir`: where a git working copy's hooks live (off the `Vcs` trait: only git has hooks).

use super::git_hooks_folder::git_hooks_folder;
use super::{GitVcs, VcsError};
use std::path::{Path, PathBuf};

impl GitVcs {
    /// The `folder` of `git_hooks_folder` (question 47, `hooks_folder`): the absolute folder git runs the
    /// repository's hooks from, honouring `core.hooksPath` and a linked worktree's shared hooks folder; its errors are
    /// `git_hooks_folder`'s. The fork's `gitHooksDir` (4fdda779 src/sync/git-hooks.ts:75).
    pub fn hooks_dir(&self, dir: &Path) -> Result<PathBuf, VcsError> {
        git_hooks_folder(self.policy, dir).map(|hooks| hooks.folder)
    }
}
