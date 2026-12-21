use ccvcslib_data::{GitEnvPolicy, MergeOutcome, Revision, VcsError};
use ccvcslib_run_api::{GitLimit, GitRequest, GitRun};
use ccvcslib_text::{check_full_revision_id, GIT_ENV_STORED, run_failure};
use crate::read_merge_tree;
use std::path::Path;

pub fn git_merge_trees(
    run: &impl GitRun,
    policy: GitEnvPolicy,
    dir: &Path,
    ours: &Revision,
    theirs: &Revision,
    base: Option<&Revision>,
    attributes_from: &Revision,
) -> Result<MergeOutcome, VcsError> {
    [ours, theirs].into_iter().chain(base).chain([attributes_from]).try_for_each(check_full_revision_id)?;
    let attr_source = format!("--attr-source={}", attributes_from.0);
    let merge_base = base.map(|base| format!("--merge-base={}", base.0));
    let mut args = vec![attr_source.as_str(), "merge-tree", "--write-tree", "-z", "--name-only"];
    args.extend(merge_base.as_deref());
    args.extend(["--end-of-options", ours.0.as_str(), theirs.0.as_str()]);
    let output = run.output(&GitRequest::new(dir, &args, policy, &GIT_ENV_STORED, None, GitLimit::Bounded))?;
    read_merge_tree(output.status.code(), &output.stdout, &output.stderr)
        .map_err(|error| run_failure(error, &args, &output.status))
}
