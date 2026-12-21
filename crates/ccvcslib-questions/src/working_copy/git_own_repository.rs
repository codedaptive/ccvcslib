use ccvcslib_data::OwnRepository;
use ccvcslib_text::gitdir_target;
use ccvcslib_run_api::{GitFiles, PathKind};
use std::path::Path;

pub fn git_own_repository(files: &impl GitFiles, dir: &Path) -> OwnRepository {
    let git = dir.join(".git");
    match files.kind(&git, true) {
        Ok(PathKind::Folder) => return OwnRepository::Embedded,
        Ok(PathKind::File) => {}
        _ => return OwnRepository::None,
    }
    let text = files.read_bytes(&git).ok().map(|bytes| String::from_utf8_lossy(&bytes).into_owned());
    match text.as_deref().and_then(gitdir_target) {
        Some(target) if points_into_worktrees(target) => OwnRepository::OtherWorkingCopy,
        _ => OwnRepository::Embedded,
    }
}

fn points_into_worktrees(target: &str) -> bool {
    let segments: Vec<&str> = target.split(['/', '\\']).collect();
    let before_last = segments.len().saturating_sub(1);
    (0..before_last).any(|i| {
        segments[i] == ".git"
            && (segments.get(i + 1) == Some(&"worktrees") && i + 1 < before_last
                || segments.get(i + 1) == Some(&"modules")
                    && segments.get(i + 2).is_some_and(|name| !name.is_empty())
                    && segments.get(i + 3) == Some(&"worktrees")
                    && i + 3 < before_last)
    })
}
