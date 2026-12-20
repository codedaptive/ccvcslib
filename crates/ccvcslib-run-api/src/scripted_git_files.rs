use crate::ScriptedPath;
use std::collections::HashMap;
use std::path::PathBuf;
use std::sync::Mutex;

mod asked;
mod git_files;
mod lookup;
mod new;

pub struct ScriptedGitFiles {
    paths: HashMap<PathBuf, ScriptedPath>,
    home: Option<PathBuf>,
    asked: Mutex<Vec<PathBuf>>,
}
