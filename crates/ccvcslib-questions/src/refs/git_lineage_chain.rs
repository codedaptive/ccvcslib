use super::git_ref_value;
use ccvcslib_data::{GitEnvPolicy, Revision, VcsError};
use ccvcslib_run_api::GitRun;
use ccvcslib_text::{layer_above_candidates, GIT_READ_ENV};
use std::path::Path;

pub(crate) fn git_lineage_chain(
    run: &impl GitRun,
    policy: GitEnvPolicy,
    dir: &Path,
    config: &[u8],
    own: Option<&str>,
) -> Result<Vec<(String, Revision)>, VcsError> {
    let mut chain: Vec<(String, Revision)> = Vec::new();
    'layers: loop {
        let current = chain.last().map(|(name, _)| name.as_str()).or(own);
        for name in layer_above_candidates(config, current) {
            let full = format!("refs/heads/{name}");
            let Some(id) = git_ref_value(run, policy, dir, &full, &GIT_READ_ENV)? else { continue };
            if own == Some(name.as_str()) || chain.iter().any(|(seen, _)| seen == &name) {
                return Ok(chain);
            }
            chain.push((name, id));
            continue 'layers;
        }
        return Ok(chain);
    }
}
