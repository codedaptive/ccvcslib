use ccvcslib_data::{GitEnvPolicy, NestedPin, VcsError};
use ccvcslib_run_api::{reply_bytes, GitRun};
use ccvcslib_text::parse_nested_pins;
use std::path::Path;

/// `git ls-files -z -s --full-name -- :/` in `dir`, read by `parse_nested_pins`. `-z` keeps each path's bytes with
/// no quoting; `-s` gives each entry's mode, object and stage; `--full-name` and the `:/` pathspec (top magic) cover
/// the whole working copy from any folder of it, paths from its top. Both policies remove an inherited
/// `GIT_LITERAL_PATHSPECS`, which would make git read `:/` as a file name. Answers what Tensile's
/// runners ask git for an index's nested repositories.
pub fn git_nested_repository_pins(run: &impl GitRun, policy: GitEnvPolicy, dir: &Path) -> Result<Vec<NestedPin>, VcsError> {
    let args = ["ls-files", "-z", "-s", "--full-name", "--", ":/"];
    parse_nested_pins(&reply_bytes(run.reply(&crate::read_request(dir, &args, policy))?)?)
}
