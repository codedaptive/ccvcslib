//! `ConfigScope`: the level of git's configuration a setting came from, as `Vcs::config_origin` answers it.
//!
//! No sibling unit tests: it is plain data with no logic; what it carries is tested through `config_origin` in
//! `tests/vcs/git_vcs_config_origin.rs`.

/// The scope of question 92's answer, as `git config --show-scope` names it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ConfigScope {
    /// The system file: `$(prefix)/etc/gitconfig`, or the file `GIT_CONFIG_SYSTEM` names.
    System,
    /// The user's file: `~/.gitconfig` or `$XDG_CONFIG_HOME/git/config`, or the file `GIT_CONFIG_GLOBAL` names.
    Global,
    /// The repository's own file: `config` in its common git folder (`.git/config` in a plain working copy).
    Local,
    /// The working tree's own file: `config.worktree` in its git folder, read where `extensions.worktreeConfig` is on.
    Worktree,
}
