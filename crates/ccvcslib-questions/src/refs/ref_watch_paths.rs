use ccvcslib_run_api::GitFiles;
use std::path::{Path, PathBuf};

const PER_WORKTREE: [&str; 3] = ["refs/worktree/", "refs/bisect/", "refs/rewritten/"];

pub(crate) fn ref_watch_paths(files: &impl GitFiles, own: &Path, common: &Path, name: &str) -> Vec<PathBuf> {
    let base = if PER_WORKTREE.iter().any(|prefix| name.starts_with(prefix)) { own } else { common };
    let loose = base.join(name);
    let watched = loose.ancestors()
        .find(|path| *path == base || files.kind(path, false).is_ok())
        .unwrap_or(base)
        .to_path_buf();
    let packed = common.join("packed-refs");
    [Some(watched), files.kind(&packed, false).is_ok().then_some(packed)].into_iter().flatten().collect()
}
