use super::ScriptedGitFiles;
use std::path::PathBuf;

impl ScriptedGitFiles {
    pub fn asked(&self) -> Vec<PathBuf> {
        self.asked.lock().unwrap_or_else(|error| error.into_inner()).clone()
    }
}
