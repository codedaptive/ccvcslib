use super::ScriptedGitFiles;
use crate::ScriptedPath;
use std::path::PathBuf;
use std::sync::Mutex;

impl ScriptedGitFiles {
    pub fn new(paths: Vec<(PathBuf, ScriptedPath)>, home: Option<PathBuf>) -> Self {
        Self { paths: paths.into_iter().collect(), home, asked: Mutex::default() }
    }
}
