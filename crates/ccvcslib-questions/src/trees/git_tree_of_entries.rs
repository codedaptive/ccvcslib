use ccvcslib_data::{GitEnvPolicy, Revision, TreeEntry, TreeEntryAt, VcsError};
use ccvcslib_run_api::{GitFiles, GitLimit, GitRequest, GitRun, reply_bytes};
use ccvcslib_text::{GIT_ENV_STORED, index_info_stdin, refuse_tree_entries};
use crate::{TempIndex, reply_tree_id};
use std::path::Path;

pub fn git_tree_of_entries(
    run: &impl GitRun,
    files: &impl GitFiles,
    policy: GitEnvPolicy,
    dir: &Path,
    entries: &[TreeEntryAt],
) -> Result<Revision, VcsError> {
    refuse_tree_entries(entries)?;
    let taken = entries.iter().map(|entry| TreeEntry { id: entry.id.clone(), kind: entry.kind }).collect::<Vec<_>>();
    let lines = entries.iter().zip(&taken).map(|(entry, taken)| (entry.path.as_str(), Some(taken))).collect::<Vec<_>>();
    let index = TempIndex::make(files)?;
    let env = [GIT_ENV_STORED.as_slice(), &index.env()].concat();
    let invoke = |args: &[&str], input: Option<&[u8]>| {
        run.reply(&GitRequest::new(dir, args, policy, &env, input, GitLimit::BoundedWrite))
    };
    if !lines.is_empty() {
        reply_bytes(invoke(&["update-index", "-z", "--index-info"], Some(index_info_stdin(&lines, 0).as_slice()))?)?;
    }
    reply_tree_id(invoke(&["write-tree"], None)?)
}
