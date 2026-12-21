use ccvcslib_data::{GitEnvPolicy, ReplayOutcome, Revision, VcsError};
use ccvcslib_run_api::GitRun;
use ccvcslib_text::{check_full_ref_name, check_full_revision_id};
use crate::git_replay_usage;
use super::replay_with_usage;
use std::path::Path;

pub fn git_replay_onto(
    run: &impl GitRun,
    policy: GitEnvPolicy,
    dir: &Path,
    base: &Revision,
    tip_ref: &str,
    onto: &Revision,
    attributes_from: &Revision,
) -> Result<ReplayOutcome, VcsError> {
    [base, onto, attributes_from].into_iter().try_for_each(check_full_revision_id)?;
    check_full_ref_name(tip_ref)?;
    replay_with_usage(run, policy, dir, [base, onto, attributes_from], tip_ref, git_replay_usage(run, policy, dir)?)
}
