use ccvcslib_data::{GitEnvPolicy, Revision, RevisionEntryKind, TreeEntry, TreeWithPathsOutcome, TreeWithPathsRefusal, VcsError};
use ccvcslib_run_api::{GitFiles, GitLimit, GitRequest, GitRun, reply_bytes};
use ccvcslib_text::{GIT_ENV_STORED, GIT_READ_CONFIG, check_full_revision_id, index_info_stdin, parse_tree_entry, refuse_tree_paths};
use crate::{TempIndex, reply_tree_id};
use std::path::Path;

pub fn git_tree_with_paths(
    run: &impl GitRun,
    files: &impl GitFiles,
    policy: GitEnvPolicy,
    dir: &Path,
    base: &Revision,
    from: &Revision,
    paths: &[String],
) -> Result<TreeWithPathsOutcome, VcsError> {
    check_full_revision_id(base)?;
    check_full_revision_id(from)?;
    if let Some(refusal) = refuse_tree_paths(paths) {
        return Ok(TreeWithPathsOutcome::Refused(refusal));
    }
    let names = paths.iter().map(String::as_str).collect::<Vec<_>>();
    let taken = if names.is_empty() { Vec::new() } else { entries_at(run, policy, dir, from, &names)? };
    if let Some(path) = first_folder(&names, &taken) {
        return Ok(TreeWithPathsOutcome::Refused(TreeWithPathsRefusal::FolderInFrom { path }));
    }
    let lacking = names.iter().zip(&taken).filter_map(|(name, entry)| entry.is_none().then_some(*name)).collect::<Vec<_>>();
    if !lacking.is_empty() {
        if let Some(path) = first_folder(&lacking, &entries_at(run, policy, dir, base, &lacking)?) {
            return Ok(TreeWithPathsOutcome::Refused(TreeWithPathsRefusal::FolderInBase { path }));
        }
    }
    let lines = names.iter().zip(&taken).map(|(name, entry)| (*name, entry.as_ref())).collect::<Vec<_>>();
    let index = TempIndex::make(files)?;
    let env = [GIT_ENV_STORED.as_slice(), &index.env()].concat();
    let invoke = |args: &[&str], input: Option<&[u8]>| {
        run.reply(&GitRequest::new(dir, args, policy, &env, input, GitLimit::BoundedWrite))
    };
    reply_bytes(invoke(&["read-tree", "--end-of-options", &base.0], None)?)?;
    reply_bytes(invoke(&["update-index", "-z", "--index-info"], Some(index_info_stdin(&lines, base.0.len()).as_slice()))?)?;
    Ok(TreeWithPathsOutcome::Tree(reply_tree_id(invoke(&["write-tree"], None)?)?))
}

fn entries_at(
    run: &impl GitRun,
    policy: GitEnvPolicy,
    dir: &Path,
    tree: &Revision,
    paths: &[&str],
) -> Result<Vec<Option<TreeEntry>>, VcsError> {
    let command = [&["ls-tree", "-z", "--full-tree", "--end-of-options", &tree.0, "--"], paths].concat();
    let args = [GIT_READ_CONFIG.as_slice(), &command].concat();
    let env = [GIT_ENV_STORED.as_slice(), &[("GIT_LITERAL_PATHSPECS", Some("1"))]].concat();
    let stdout = reply_bytes(run.reply(&GitRequest::new(dir, &args, policy, &env, None, GitLimit::Bounded))?)?;
    paths.iter().map(|path| parse_tree_entry(&stdout, path)).collect()
}

fn first_folder(paths: &[&str], entries: &[Option<TreeEntry>]) -> Option<String> {
    let folder = |entry: &Option<TreeEntry>| entry.as_ref().is_some_and(|e| e.kind == RevisionEntryKind::Folder);
    paths.iter().zip(entries).find(|(_, entry)| folder(entry)).map(|(path, _)| path.to_string())
}
