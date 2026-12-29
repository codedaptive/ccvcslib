use crate::{GitFilesAsked, ScriptedPath};
use std::collections::HashMap;
use std::path::PathBuf;
use std::sync::Mutex;

mod asked;
mod child_names;
#[cfg(test)]
mod child_names_tests;
mod git_files;
mod implicit_folder;
#[cfg(test)]
mod implicit_folder_tests;
mod lookup;
mod new;
mod record;
mod resolve;
#[cfg(test)]
mod resolve_tests;
#[cfg(test)]
mod test_tree;
mod tree;
mod with_cwd;
mod with_temp_dir;

type Tree = HashMap<PathBuf, ScriptedPath>;

pub struct ScriptedGitFiles {
    paths: Mutex<Tree>,
    next_name: std::sync::atomic::AtomicUsize,
    temp_dir: PathBuf,
    cwd: PathBuf,
    home: Option<PathBuf>,
    asked: Mutex<Vec<GitFilesAsked>>,
}
