use ccvcslib_text::check_full_ref_name;
use ccvcslib_text::check_full_revision_id;
use ccvcslib_text::GIT_ENV_STORED;
use ccvcslib_run_api::GitLimit;
use super::git_replay_usage::git_replay_usage;
use ccvcslib_git_run::git_run_output;
use super::read_replay::read_replay;
use ccvcslib_data::ReplayUsage;
use ccvcslib_text::run_failure;
use ccvcslib_data::{GitEnvPolicy, ReplayOutcome, Revision, VcsError};
use std::path::Path;

pub fn git_replay_onto(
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
    let output = git_run_output(dir, &args, policy, &GIT_ENV_STORED, None, GitLimit::Unlimited)?;
    read_replay(output.status.code(), &output.stdout, &output.stderr)
        .map_err(|error| run_failure(error, &args, &output.status))
}
