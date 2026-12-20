use super::ScriptedGitFiles;
use crate::GitFilesAsked;

impl ScriptedGitFiles {
    pub fn asked(&self) -> Vec<GitFilesAsked> {
        self.asked.lock().unwrap_or_else(|error| error.into_inner()).clone()
    }
}
