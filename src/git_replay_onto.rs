//! `git_replay_onto`: a range of commits replayed onto another commit by `git replay`, the ref moves proposed and
//! none made. Its refusals before git runs are covered by git_replay_onto_tests.rs; what git writes by
//! tests/vcs/git_vcs_tree_writes.rs (`replay_onto_proposes_moves_or_reports_conflicts`).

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

/// Replays the commits of `base..tip_ref` onto `onto` and answers the ref moves git proposes, or Conflicted
/// (`read_replay`). Refused before git runs (Failed, no exit status): `base`, `onto` or `attributes_from` that
/// `check_full_revision_id` refuses ("not a revision id"), then a `tip_ref` that `check_full_ref_name` refuses. Then
/// `git_replay_usage`: Missing is Failed("this git has no replay command"). One bounded run under `policy` of `git
/// --attr-source=<attributes_from> replay [--ref-action=print] --onto <onto> --end-of-options <base>..<tip_ref>` with
/// `GIT_ENV_STORED`, so merge attributes come from `attributes_from`'s tree; the `GIT_ADVICE=0` in `GIT_ENV_STORED`
/// keeps git's graft-file hint off stderr, which must be empty for `read_replay` to read exit 1 as Conflicted.
/// `--ref-action=print` is passed when the usage names it, so git prints the updates instead of making them; a replay
/// without the option prints them by default. It is a write of objects only: git writes the replayed commits and moves
/// no ref, index or file. Through `git_run_output`, since git answers a conflict with exit 1; Unavailable when there is
/// no git, Failed when git cannot be started or its wait failed (git is then stopped).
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
    let output = git_run_output(dir, &args, policy, &GIT_ENV_STORED, None, GitLimit::Bounded)?;
    read_replay(output.status.code(), &output.stdout, &output.stderr)
        .map_err(|error| run_failure(error, &args, &output.status))
}
