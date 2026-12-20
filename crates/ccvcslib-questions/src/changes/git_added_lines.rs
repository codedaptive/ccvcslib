use ccvcslib_run_api::GitRun;
use crate::read_request;
use ccvcslib_text::is_revision_id;
use ccvcslib_text::parse_added_lines;
use ccvcslib_run_api::reply_bytes;
use ccvcslib_data::{AddedLines, GitEnvPolicy, Revision, VcsError};
use std::path::Path;

/// `git diff -U0 --no-color --no-renames --no-ext-diff --no-prefix --no-relative --no-textconv <base> -- <paths...>`
/// in `dir`, read by `parse_added_lines`: paths relative to the top of the working copy, sorted. `base` must be an
/// object id (`is_revision_id`), checked before git runs; `paths` follow `--`, so git reads them as paths relative
/// to `dir`, never as options. `--no-prefix` keeps `diff.noprefix` and `diff.mnemonicPrefix` from changing the header
/// paths; `--no-relative` keeps the user's `diff.relative` from making them relative to `dir` and dropping files
/// outside it; `--no-textconv` keeps a textconv driver from changing the line numbers. Run through `read_request`, which
/// puts `GIT_READ_CONFIG` before the subcommand, so the diff writes no refreshed index.
pub fn git_added_lines(
    run: &impl GitRun,
    policy: GitEnvPolicy,
    dir: &Path,
    base: &Revision,
    paths: &[String],
) -> Result<Vec<AddedLines>, VcsError> {
    if !is_revision_id(&base.0) {
        return Err(VcsError::Failed("not a revision id".into()));
    }
    let mut args = vec![
        "diff",
        "-U0",
        "--no-color",
        "--no-renames",
        "--no-ext-diff",
        "--no-prefix",
        "--no-relative",
        "--no-textconv",
        &base.0,
        "--",
    ];
    args.extend(paths.iter().map(String::as_str));
    parse_added_lines(&reply_bytes(run.reply(&read_request(dir, &args, policy))?)?)
}
