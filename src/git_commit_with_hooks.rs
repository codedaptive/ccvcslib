//! `git_commit_with_hooks`: a commit of a tree, made once the repository's pre-commit and commit-msg hooks have run on
//! it against a private index and neither refused.
//! Its refusals before any run are covered by git_commit_with_hooks_tests.rs; what git and the hooks do by the
//! `commit_with_hooks_*` tests in tests/vcs/git_vcs_commit_writes.rs.

use super::check_full_revision_id::check_full_revision_id;
use super::git_check_tree::git_check_tree;
use super::git_commit_tree::git_commit_tree;
use super::git_env_stored::GIT_ENV_STORED;
use super::git_hook_run::git_hook_run;
use super::git_limit::GitLimit;
use super::git_no_hooks::GIT_NO_HOOKS;
use super::git_person_vars::GIT_PERSON_VARS;
use super::git_run_with_input::git_run_with_input;
use super::git_set_index_file::git_set_index_file;
use super::person_env::person_env;
use super::reply_bytes::reply_bytes;
use super::reply_line::reply_line;
use super::reply_tree_id::reply_tree_id;
use super::run_failure::run_failure;
use super::run_folder::RunFolder;
use super::temp_index::TempIndex;
use super::{CommitHook, GitEnvPolicy, HookedCommit, Person, Revision, VcsError};
use std::path::Path;

/// The commit `git_commit_tree` makes of `parents`, `message`, `author`, `committer` and the private index's tree as
/// the hooks left it (`tree` when no hook stages anything), made only once the repository's pre-commit and commit-msg
/// hooks have run on `tree` and neither refused, with the message as commit-msg left it. In order:
/// 1. Before any run, `git_commit_tree`'s refusals (Failed, no exit status): a tree or parent that is not a full id
///    ("not a revision id"), a refused person (`person_env`), a message holding NUL ("message contains NUL").
/// 2. A `TempIndex` is set to `tree`: in a working copy by `git_set_index_file` (the tree check, `read-tree --reset`,
///    and in a partial copy the skip-worktree marks on entries outside the cone with nothing at their paths on disk,
///    so a hook's `git status` shows none of those entries deleted); in a bare repository (one `rev-parse
///    --is-bare-repository`) by `git_check_tree` then a plain `read-tree`, since `--reset` and `-m` need a work tree
///    and the plain read needs none. These runs carry `GIT_ENV_STORED` and, but for `git_check_tree`'s, the index's
///    pairs; every run after the tree check (`read-tree`, and `git_set_index_file`'s config read, `rev-parse
///    --show-cdup`, `ls-files`, `sparse-checkout check-rules` and `update-index`) takes `-c GIT_NO_HOOKS`, so writing
///    the private index runs no hook (post-index-change among them).
/// 3. `git hook run --ignore-missing pre-commit`, through `git_hook_run`, with only the index's pairs added: git finds
///    the hook, skips one missing or not executable, and runs it with no stdin, reading `tree`'s files as staged.
/// 4. `message` in a file of its own `RunFolder`, then `git hook run --ignore-missing commit-msg -- <file>` the same
///    way; the message is then the file as the hook left it, Failed when it cannot be read, is not UTF-8 or holds NUL.
/// 5. A hook run exiting non-zero is `Refused` with its hook, git's exit code (the hook's) and its stdout then stderr
///    as lossy text; nothing is committed and after pre-commit's refusal commit-msg does not run. A hook run with no
///    exit code is Failed, naming its args and the signal that ended it; one that cannot run is Unavailable.
/// 6. `write-tree` on the private index as the hooks left it, with `-c GIT_NO_HOOKS` as the index set-up runs take,
///    read by `reply_tree_id` (Failed with git's words when it exits non-zero, as for an unmerged index), then
///    `git_commit_tree` of that tree with the hooked message, answered as `Committed`.
///
/// The index set-up and both hook runs have no time limit (a hook runs as long as the repository's does);
/// `write-tree` and `git_commit_tree` are bounded, `write-tree` never taken as stuck. Every run takes a slot, the
/// hook runs included, and the hooks' own questions take the nested slot below the hook run's (`take_git_slot`). It
/// moves no ref, writes no index or file of `dir`'s and runs no other hook. The commit holds the private index as the
/// hooks left it: a hook's `git add` is in it, a file edit it does not stage is not. The index folder and the message
/// folder are removed on every return.
pub(crate) fn git_commit_with_hooks(
    policy: GitEnvPolicy,
    dir: &Path,
    tree: &Revision,
    parents: &[Revision],
    message: &str,
    author: Option<&Person>,
    committer: Option<&Person>,
) -> Result<HookedCommit, VcsError> {
    std::iter::once(tree).chain(parents).try_for_each(check_full_revision_id)?;
    let [author_vars, committer_vars] = GIT_PERSON_VARS;
    person_env(author_vars, author)?;
    person_env(committer_vars, committer)?;
    if message.contains('\0') {
        return Err(VcsError::Failed("message contains NUL".into()));
    }
    let index = TempIndex::make()?;
    set_private_index(policy, dir, tree, &index)?;
    let pre_commit = ["hook", "run", "--ignore-missing", "pre-commit"];
    if let Some(refused) = hook_refusal(policy, dir, CommitHook::PreCommit, &pre_commit, &index)? {
        return Ok(refused);
    }
    let folder = RunFolder::make()?;
    let path = folder.path().join("message");
    let Some(file) = path.to_str() else {
        return Err(VcsError::Failed(format!("temporary message path is not UTF-8: {}", path.display()).into()));
    };
    std::fs::write(&path, message)
        .map_err(|error| VcsError::Failed(format!("cannot write the message file: {error}").into()))?;
    let commit_msg = ["hook", "run", "--ignore-missing", "commit-msg", "--", file];
    if let Some(refused) = hook_refusal(policy, dir, CommitHook::CommitMsg, &commit_msg, &index)? {
        return Ok(refused);
    }
    let bytes = std::fs::read(&path)
        .map_err(|error| VcsError::Failed(format!("cannot read the message back: {error}").into()))?;
    let hooked = String::from_utf8(bytes).map_err(|_| VcsError::Failed("hooked message is not UTF-8".into()))?;
    if hooked.contains('\0') {
        return Err(VcsError::Failed("message contains NUL".into()));
    }
    let hooked_tree = reply_tree_id(git_run_with_input(
        dir,
        &["-c", GIT_NO_HOOKS, "write-tree"],
        policy,
        &[GIT_ENV_STORED.as_slice(), &index.env()].concat(),
        None,
        GitLimit::BoundedWrite,
    ))?;
    let commit = git_commit_tree(policy, dir, &hooked_tree, parents, &hooked, author, committer)?;
    Ok(HookedCommit::Committed { commit, message: hooked })
}

/// Sets `index` to `tree`: `git_set_index_file` with `-c GIT_NO_HOOKS` in a working copy, `git_check_tree` and a plain
/// `read-tree` with `-c GIT_NO_HOOKS` in a bare repository, so no hook runs while the index is written; each run has
/// `GIT_ENV_STORED` and, but for `git_check_tree`'s, the index's pairs, and no time limit.
fn set_private_index(policy: GitEnvPolicy, dir: &Path, tree: &Revision, index: &TempIndex) -> Result<(), VcsError> {
    let env = [GIT_ENV_STORED.as_slice(), &index.env()].concat();
    let run = |args: &[&str]| git_run_with_input(dir, args, policy, &env, None, GitLimit::Unlimited);
    if reply_line(run(&["rev-parse", "--is-bare-repository"]))? != "true" {
        return git_set_index_file(policy, dir, tree, &env, &["-c", GIT_NO_HOOKS]);
    }
    git_check_tree(policy, dir, tree)?;
    reply_bytes(run(&["-c", GIT_NO_HOOKS, "read-tree", "--end-of-options", &tree.0])).map(drop)
}

/// Runs one hook through `git_hook_run` with only `index`'s pairs added: None when it exits 0, `Refused` naming
/// `hook` on any other exit code, Failed with `args` and the signal when the run has none (a signal ended git
/// itself), and `git_hook_run`'s error
/// when it answers one (NotAWorkingCopy when `dir` does not exist or is not a folder, Unavailable when it cannot run,
/// Failed when its wait failed and git was stopped).
fn hook_refusal(
    policy: GitEnvPolicy,
    dir: &Path,
    hook: CommitHook,
    args: &[&str],
    index: &TempIndex,
) -> Result<Option<HookedCommit>, VcsError> {
    let output = git_hook_run(policy, dir, args, &index.env())?;
    match output.status.code() {
        Some(0) => Ok(None),
        Some(exit) => {
            let text = String::from_utf8_lossy(&output.stdout).into_owned() + &String::from_utf8_lossy(&output.stderr);
            Ok(Some(HookedCommit::Refused { hook, exit, output: text }))
        }
        None => Err(run_failure(VcsError::Failed("hook run ended with no exit code".into()), args, &output.status)),
    }
}
