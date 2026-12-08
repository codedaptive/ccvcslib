//! `ref_lock_paths`: the lock files a write takes, from its store folders and what it writes.

use std::path::{Path, PathBuf};

/// Ref prefixes git keeps in each worktree's own store folder rather than the shared one (besides `HEAD`).
const PER_WORKTREE_PREFIXES: [&str; 3] = ["refs/bisect/", "refs/worktree/", "refs/rewritten/"];

/// The absolute lock files a write takes (spec 11), from `own`, the store folder of the working copy's own, and
/// `common`, the one it shares with its linked worktrees, both absolute. In order: `own/index.lock` when `index`; for
/// each ref of `refs`, `<ref>.lock` under `own` for `HEAD` and the per-worktree refs (`refs/bisect/`,
/// `refs/worktree/`, `refs/rewritten/`), under `common` for every other; `common/packed-refs.lock` when any ref is
/// given; `common/shallow.lock` when `shallow`; `common/config.lock` when `config`; last, `own/config.worktree.lock`
/// when `config_worktree` (git keeps `config.worktree` in each worktree's own store folder). No path twice. Runs no
/// git.
pub(crate) fn ref_lock_paths(
    own: &Path,
    common: &Path,
    index: bool,
    refs: &[String],
    shallow: bool,
    config: bool,
    config_worktree: bool,
) -> Vec<PathBuf> {
    let index_lock = index.then(|| own.join("index.lock"));
    let ref_locks = refs.iter().map(|name| {
        let store = if is_per_worktree(name) { own } else { common };
        store.join(format!("{name}.lock"))
    });
    let packed = (!refs.is_empty()).then(|| common.join("packed-refs.lock"));
    let shallow_lock = shallow.then(|| common.join("shallow.lock"));
    let config_lock = config.then(|| common.join("config.lock"));
    let worktree_config_lock = config_worktree.then(|| own.join("config.worktree.lock"));
    let mut paths: Vec<PathBuf> = Vec::new();
    let tail = packed.into_iter().chain(shallow_lock).chain(config_lock).chain(worktree_config_lock);
    for path in index_lock.into_iter().chain(ref_locks).chain(tail) {
        if !paths.contains(&path) {
            paths.push(path);
        }
    }
    paths
}

/// Whether git keeps the ref `name` in each worktree's own store folder.
fn is_per_worktree(name: &str) -> bool {
    name == "HEAD" || PER_WORKTREE_PREFIXES.iter().any(|prefix| name.starts_with(prefix))
}
