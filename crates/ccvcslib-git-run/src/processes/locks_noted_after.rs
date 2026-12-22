use crate::CallScope;
use std::path::PathBuf;

pub fn locks_noted_after<T>(locks: &[PathBuf], run: impl FnOnce() -> T) -> (T, Vec<PathBuf>) {
    if locks.is_empty() || !CallScope::armed() || CallScope::stopped().is_some() {
        return (run(), vec![]);
    }
    let absent_before: Vec<&PathBuf> = locks.iter().filter(|path| path.symlink_metadata().is_err()).collect();
    let answer = run();
    if CallScope::stopped().is_none() {
        return (answer, vec![]);
    }
    let paths: Vec<PathBuf> = absent_before.into_iter().filter(|path| path.symlink_metadata().is_ok()).cloned().collect();
    CallScope::note_locks_left(paths.iter().cloned());
    (answer, paths)
}
