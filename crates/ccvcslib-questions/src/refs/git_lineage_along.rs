use super::{git_layers, git_lineage_head, lineage_folder};
use crate::read_request;
use ccvcslib_data::{GitEnvPolicy, Lineage, Revision, VcsError, VcsFailure};
use ccvcslib_run_api::{reply_error, reply_line, GitFiles, GitReply, GitRun};
use ccvcslib_text::is_option_like;
use std::path::Path;

pub fn git_lineage_along(
    run: &impl GitRun,
    files: &impl GitFiles,
    policy: GitEnvPolicy,
    dir: &Path,
    above: &[&str],
) -> Result<Lineage, VcsError> {
    refuse_names(above)?;
    lineage_folder(files, dir)?;
    validate_names(run, policy, dir, above)?;
    let Some(head) = git_lineage_head(run, files, policy, dir)? else { return Ok(Lineage::Flat) };
    let mut chain = Vec::with_capacity(above.len() + 1);
    for &name in above {
        let target = format!("refs/heads/{name}^{{commit}}");
        let args = ["rev-parse", "--verify", "--end-of-options", &target];
        let id = match run.reply(&read_request(dir, &args, policy))? {
            GitReply::Exit { status, stderr, .. } => {
                let first = stderr.lines().next().unwrap_or_default();
                return Err(VcsError::Failed(VcsFailure::new(first, status)));
            }
            reply => Revision(reply_line(reply)?),
        };
        chain.push((Some(name.to_owned()), id));
    }
    chain.push(head);
    git_layers(run, policy, dir, chain).map(Lineage::Layers)
}

fn invalid() -> VcsError {
    VcsError::Failed("not a branch name".into())
}

fn refuse_names(above: &[&str]) -> Result<(), VcsError> {
    if above.iter().any(|name| name.is_empty() || is_option_like(name) || name.contains('\0')) {
        return Err(invalid());
    }
    Ok(())
}

fn validate_names(run: &impl GitRun, policy: GitEnvPolicy, dir: &Path, above: &[&str]) -> Result<(), VcsError> {
    for &name in above {
        let args = ["check-ref-format", "--branch", name];
        match run.reply(&read_request(dir, &args, policy))? {
            GitReply::Ok(_) => (),
            GitReply::Exit { .. } => return Err(invalid()),
            other => return Err(reply_error(other)),
        }
    }
    Ok(())
}
