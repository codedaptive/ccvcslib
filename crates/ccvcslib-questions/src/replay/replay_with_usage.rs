use crate::read_replay;
use ccvcslib_data::{GitEnvPolicy, ReplayOutcome, ReplayUsage, Revision, VcsError};
use ccvcslib_run_api::{GitLimit, GitRequest, GitRun};
use ccvcslib_text::{GIT_ENV_STORED, run_failure};
use std::path::Path;

pub(crate) fn replay_with_usage(
    run: &impl GitRun,
    policy: GitEnvPolicy,
    dir: &Path,
    [base, onto, attributes_from]: [&Revision; 3],
    tip_ref: &str,
    usage: ReplayUsage,
) -> Result<ReplayOutcome, VcsError> {
    let ref_action = match usage {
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
    let output = run.output(&GitRequest::new(dir, &args, policy, &GIT_ENV_STORED, None, GitLimit::Unlimited))?;
    read_replay(output.status.code(), &output.stdout, &output.stderr)
        .map_err(|error| run_failure(error, &args, &output.status))
}
