use super::{git_dirs, ref_watch_paths};
use ccvcslib_data::{HeadTarget, VcsError};
use ccvcslib_run_api::GitFiles;
use ccvcslib_text::{cannot_read, read_head_target, reftable_refs};
use std::io::ErrorKind;
use std::path::{Path, PathBuf};

pub fn git_head_watch_paths(files: &impl GitFiles, dir: &Path) -> Result<Vec<PathBuf>, VcsError> {
    let (own, common) = git_dirs(files, dir)?;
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
    let mut paths = vec![head];
    paths.extend(ref_watch_paths(files, own, common, name));
    Ok(paths)
}
