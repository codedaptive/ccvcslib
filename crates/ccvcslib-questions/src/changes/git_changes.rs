use crate::{git_resolve_revision, TempIndex};
use ccvcslib_data::{Changes, ChangesSince, GitEnvPolicy, VcsError};
use ccvcslib_run_api::{reply_text, GitFiles, GitLimit, GitRequest, GitRun};
use ccvcslib_text::{is_revision_id, parse_changes_status, GIT_ENV_STORED, GIT_READ_ENV};
use std::path::Path;

pub fn git_changes(
    run: &impl GitRun,
    files: &impl GitFiles,
    policy: GitEnvPolicy,
    dir: &Path,
    since: &ChangesSince,
) -> Result<Option<Changes>, VcsError> {
    let (range, temp) = match since {
        ChangesSince::Revision(id) if is_revision_id(&id.0) => {
            (id.0.as_str(), Some(TempIndex::seeded(run, files, policy, dir, &GIT_READ_ENV)?))
        }
        ChangesSince::Revision(_) => return Err(VcsError::Failed("not a revision id".into())),
        ChangesSince::LastRevision => match git_resolve_revision(run, policy, dir, "HEAD~1")? {
            Some(_) => ("HEAD~1...HEAD", None),
            None => return Ok(None),
        },
    };
    let env: Vec<_> = temp.iter().flat_map(TempIndex::env).chain(GIT_ENV_STORED).chain(GIT_READ_ENV).collect();
    let diff = |args: &[&str]| run.reply(&GitRequest::new(dir, args, policy, &env, None, GitLimit::Bounded));
    let status =
        ["-c", "core.quotePath=false", "diff", "--name-status", "--find-renames", "--relative", "-z", range, "--"];
    let paths = parse_changes_status(&reply_text(diff(&status)?)?);
    if paths.is_empty() {
        return Ok(Some(Changes { paths, patch: Some(String::new()) }));
    }
    let patch = [
        "-c",
        "core.quotePath=false",
        "diff",
        "--unified=0",
        "--inter-hunk-context=0",
        "--no-color",
        "--no-ext-diff",
        "--no-textconv",
        "--find-renames",
        "--relative",
        "--src-prefix=a/",
        "--dst-prefix=b/",
        range,
        "--",
    ];
    Ok(Some(Changes { paths, patch: reply_text(diff(&patch)?).ok() }))
}
