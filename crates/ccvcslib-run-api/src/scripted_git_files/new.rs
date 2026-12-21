use super::ScriptedGitFiles;
use crate::ScriptedPath;
use std::path::PathBuf;
use std::sync::Mutex;

impl ScriptedGitFiles {
    pub fn new(paths: Vec<(PathBuf, ScriptedPath)>, home: Option<PathBuf>) -> Self {
        Self {
            paths: Mutex::new(paths.into_iter().collect()),
            home,
            next_name: Default::default(),
            temp_dir: "temp".into(),
            cwd: "cwd".into(),
            asked: Mutex::default(),
        }
    }
}
