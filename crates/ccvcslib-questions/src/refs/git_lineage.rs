use super::{git_layers, git_lineage_chain, git_lineage_config, git_lineage_head};
use ccvcslib_data::{GitEnvPolicy, Lineage, VcsError};
use ccvcslib_run_api::{GitFiles, GitRun};
use std::path::Path;

pub fn git_lineage(
    run: &impl GitRun,
    files: &impl GitFiles,
    policy: GitEnvPolicy,
    dir: &Path,
) -> Result<Lineage, VcsError> {
    let Some(head) = git_lineage_head(run, files, policy, dir)? else { return Ok(Lineage::Flat) };
    let config = git_lineage_config(run, policy, dir)?;
    let above = git_lineage_chain(run, policy, dir, &config, head.0.as_deref())?;
    let mut chain: Vec<_> = above.into_iter().rev().map(|(name, id)| (Some(name), id)).collect();
    chain.push(head);
    git_layers(run, policy, dir, chain).map(Lineage::Layers)
}
