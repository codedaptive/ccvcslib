use super::check_full_ref_name::check_full_ref_name;
use super::check_full_revision_id::check_full_revision_id;
use super::git_env_stored::GIT_ENV_STORED;
use super::git_limit::GitLimit;
use super::git_replay_usage::git_replay_usage;
use super::git_run_output::git_run_output;
use super::read_replay::read_replay;
use super::replay_usage::ReplayUsage;
use super::run_failure::run_failure;
use super::{GitEnvPolicy, ReplayOutcome, Revision, VcsError};
use std::path::Path;

pub(crate) const REPLAY_LIMIT: GitLimit = GitLimit::BoundedWrite;

pub(crate) fn git_replay_onto(
    policy: GitEnvPolicy,
    dir: &Path,
    base: &Revision,
    tip_ref: &str,
    onto: &Revision,
    attributes_from: &Revision,
) -> Result<ReplayOutcome, VcsError> {
    [base, onto, attributes_from].into_iter().try_for_each(check_full_revision_id)?;
    check_full_ref_name(tip_ref)?;
    let ref_action = match git_replay_usage(policy, dir)? {
        ReplayUsage::Missing => return Err(VcsError::Failed("this git has no replay command".into())),
        ReplayUsage::Present { ref_action } => ref_action,
    };
    let attr_source = format!("--attr-source={}", attributes_from.0);
    let range = format!("{}..{tip_ref}", base.0);
    let mut args = vec![attr_source.as_str(), "replay"];
    if ref_action {
        args.push("--ref-action=print");
    }
    args.extend(["--onto", onto.0.as_str(), "--end-of-options", range.as_str()]);
    let output = git_run_output(dir, &args, policy, &GIT_ENV_STORED, None, REPLAY_LIMIT)?;
    read_replay(output.status.code(), &output.stdout, &output.stderr)
        .map_err(|error| run_failure(error, &args, &output.status))
}
