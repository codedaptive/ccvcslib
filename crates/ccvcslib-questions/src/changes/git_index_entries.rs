use ccvcslib_run_api::GitRun;
use ccvcslib_text::GIT_ENV_STORED;
use ccvcslib_run_api::GitLimit;
use ccvcslib_text::GIT_READ_CONFIG;
use ccvcslib_text::GIT_READ_ENV;
use crate::git_request;
use ccvcslib_text::parse_index_entries;
use ccvcslib_run_api::reply_bytes;
use ccvcslib_data::{GitEnvPolicy, IndexEntry, VcsError};
use std::path::Path;

/// `git ls-files -s -z --full-name -- :/` in `dir`, read by `parse_index_entries`: one git call. `-s` prints each
/// entry's mode, object and stage, so an unmerged path gives one record per stage; `-z` keeps each path's bytes with
/// no quoting; `--full-name` and the `:/` pathspec (top magic) cover the whole index from any folder of the working
/// copy, paths from its top. Without `--sparse`, git expands a sparse index, so a partial copy's entries outside its
/// cone are listed. No caller value reaches git. Bounded, with `GIT_READ_CONFIG` (`-c diff.autoRefreshIndex=false`)
/// before the subcommand, as every read passes it, `GIT_ENV_STORED`, so the ids are the
/// stored ones, and `GIT_READ_ENV`, so a partial clone fetches nothing; `GIT_OPTIONAL_LOCKS=0` comes from the policy
/// (`git_env_sets`), which also removes (`git_env_removes`) an inherited `GIT_LITERAL_PATHSPECS`, which would make git
/// read `:/` as a file name.
pub fn git_index_entries(run: &impl GitRun, policy: GitEnvPolicy, dir: &Path) -> Result<Vec<IndexEntry>, VcsError> {
    let command = ["ls-files", "-s", "-z", "--full-name", "--", ":/"];
    let args = [GIT_READ_CONFIG.as_slice(), &command].concat();
    let env = [GIT_ENV_STORED.as_slice(), &GIT_READ_ENV].concat();
    let reply = run.reply(&git_request(dir, &args, policy, &env, None, GitLimit::Bounded))?;
    parse_index_entries(&reply_bytes(reply)?)
}
