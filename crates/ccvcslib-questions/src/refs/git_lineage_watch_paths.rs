use super::{
    git_dirs, git_head_watch_paths, git_lineage_chain, git_lineage_checked_out, git_lineage_config,
    lineage_watch_root, ref_watch_paths,
};
use ccvcslib_data::{GitEnvPolicy, VcsError};
use ccvcslib_run_api::{GitFiles, GitRun};
use ccvcslib_text::{layer_above_candidates, lineage_trunk};
use std::path::{Path, PathBuf};

pub fn git_lineage_watch_paths(
    run: &impl GitRun,
    files: &impl GitFiles,
    policy: GitEnvPolicy,
    dir: &Path,
) -> Result<Vec<PathBuf>, VcsError> {
    let Some((branch, _)) = git_lineage_checked_out(run, files, policy, dir)? else {
        return Ok(Vec::new());
    };
    let root = lineage_watch_root(run, files, policy, dir)?;
    let mut paths = git_head_watch_paths(files, &root)?;
    let (own, common) = git_dirs(files, &root)?;
    let config_path = common.join("config");
    if files.kind(&config_path, false).is_ok() {
        paths.push(config_path);
    }
    let worktree = own.join("config.worktree");
    if files.kind(&worktree, false).is_ok() {
        paths.push(worktree);
    }
    if paths.contains(&own.join("reftable/tables.list")) {
        return Ok(paths);
    }
    let config = git_lineage_config(run, policy, dir)?;
    let chain = git_lineage_chain(run, policy, dir, &config, branch.as_deref())?;
    let layers = std::iter::once(branch.as_deref()).chain(chain.iter().map(|(name, _)| Some(name.as_str())));
    let candidates = layers.flat_map(|layer| layer_above_candidates(&config, layer));
    for name in candidates.chain(lineage_trunk(&config)) {
        if name.split(['/', '\\']).any(|part| matches!(part, "" | "." | "..")) {
            continue;
        }
        for path in ref_watch_paths(files, &own, &common, &format!("refs/heads/{name}")) {
            if !paths.contains(&path) {
                paths.push(path);
            }
        }
    }
    Ok(paths)
}
