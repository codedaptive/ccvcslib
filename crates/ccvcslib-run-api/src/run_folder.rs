use crate::GitFiles;
use std::path::PathBuf;

mod drop;
mod make;
mod path;

pub struct RunFolder<'a, F: GitFiles> {
    files: &'a F,
    path: PathBuf,
}
