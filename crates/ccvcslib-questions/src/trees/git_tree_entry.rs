use ccvcslib_run_api::GitRun;
use ccvcslib_text::{check_full_revision_id, tree_path_bytes};
use ccvcslib_text::GIT_ENV_STORED;
use ccvcslib_run_api::{GitLimit, GitRequest};
use ccvcslib_text::GIT_READ_CONFIG;
use ccvcslib_text::GIT_READ_ENV;
use ccvcslib_text::parse_tree_entry;
use ccvcslib_run_api::reply_bytes;
use ccvcslib_data::{GitEnvPolicy, Revision, TreeEntry, VcsError};
use std::ffi::OsStr;
use std::path::Path;

pub fn git_tree_entry(
    run: &impl GitRun,
    policy: GitEnvPolicy,
    dir: &Path,
    tree: &Revision,
    path: &Path,
) -> Result<Option<TreeEntry>, VcsError> {
    check_full_revision_id(tree)?;
    let bytes = tree_path_bytes(path)?;
    let command = [
        OsStr::new("ls-tree"),
        OsStr::new("-z"),
        OsStr::new("--full-tree"),
        OsStr::new("--end-of-options"),
        OsStr::new(&tree.0),
        OsStr::new("--"),
        path.as_os_str(),
    ];
    let args: Vec<&OsStr> = GIT_READ_CONFIG.iter().map(OsStr::new).chain(command).collect();
    let env = [GIT_ENV_STORED.as_slice(), &[("GIT_LITERAL_PATHSPECS", Some("1"))], &GIT_READ_ENV].concat();
    let reply = run.reply(&GitRequest::new(dir, &args, policy, &env, None, GitLimit::Bounded))?;
    parse_tree_entry(&reply_bytes(reply)?, bytes)
}
