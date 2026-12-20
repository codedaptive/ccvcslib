use crate::locks_noted_after;
use std::path::PathBuf;

pub fn locks_left_after<T>(locks: &[PathBuf], run: impl FnOnce() -> T) -> T {
    locks_noted_after(locks, run).0
}
