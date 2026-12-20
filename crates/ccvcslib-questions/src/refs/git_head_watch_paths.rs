use ccvcslib_text::cannot_read;
use crate::git_worktree_link;
use ccvcslib_data::HeadTarget;
use ccvcslib_text::read_head_target;
use ccvcslib_text::reftable_refs;
use ccvcslib_data::{VcsError, WorktreeLink};
use ccvcslib_run_api::GitFiles;
use std::io::ErrorKind;
use std::path::{Path, PathBuf};

const PER_WORKTREE: [&str; 3] = ["refs/worktree/", "refs/bisect/", "refs/rewritten/"];

pub fn git_head_watch_paths(files: &impl GitFiles, dir: &Path) -> Result<Vec<PathBuf>, VcsError> {
    let (own, common) = match git_worktree_link(files, dir)? {
        WorktreeLink::Folder => (dir.join(".git"), dir.join(".git")),
        WorktreeLink::Linked { admin, common } => (admin.clone(), common.unwrap_or(admin)),
        WorktreeLink::Absent => return Err(VcsError::Failed("no .git of its own".into())),
        WorktreeLink::Unknown => {
            return Err(VcsError::Failed(format!("not a git folder or link: {}", dir.join(".git").display()).into()))
        }
    };
    let config_path = common.join("config");
    let config = match files.read_bytes(&config_path) {
        Ok(bytes) => bytes,
        Err(error) if error.kind() == ErrorKind::NotFound => Vec::new(),
        Err(error) => return Err(cannot_read(&config_path, error)),
    };
    let paths = if reftable_refs(&config, &config_path)? {
        reftable_paths(files, &own, &common)?
    } else {
        files_paths(files, &own, &common)?
    };
    let mut once = Vec::with_capacity(paths.len());
    for path in paths {
        if !once.contains(&path) {
            once.push(path);
        }
    }
    Ok(once)
}

fn reftable_paths(files: &impl GitFiles, own: &Path, common: &Path) -> Result<Vec<PathBuf>, VcsError> {
    [own, common]
        .into_iter()
        .map(|git_dir| {
            let list = git_dir.join("reftable").join("tables.list");
            files.kind(&list, false).map(|_| list.clone()).map_err(|error| cannot_read(&list, error))
        })
        .collect()
}

fn files_paths(files: &impl GitFiles, own: &Path, common: &Path) -> Result<Vec<PathBuf>, VcsError> {
    let head = own.join("HEAD");
    let bytes = files.read_bytes(&head).map_err(|error| cannot_read(&head, error))?;
    let name = match read_head_target(&bytes) {
        None => return Err(VcsError::Failed(format!("not a ref or full id: {}", head.display()).into())),
        Some(HeadTarget::Detached) => return Ok(vec![head]),
        Some(HeadTarget::Ref(name)) => name,
    };
    let base = if PER_WORKTREE.iter().any(|prefix| name.starts_with(prefix)) { own } else { common };
    let loose = base.join(name);
    let watched = loose.ancestors().find(|path| *path == base || files.kind(path, false).is_ok()).unwrap_or(base).to_path_buf();
    let packed = common.join("packed-refs");
    Ok([Some(head), Some(watched), files.kind(&packed, false).is_ok().then_some(packed)].into_iter().flatten().collect())
}
