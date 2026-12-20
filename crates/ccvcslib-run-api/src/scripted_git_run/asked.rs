use super::ScriptedGitRun;
use crate::GitAsked;

impl ScriptedGitRun {
    pub fn asked(&self) -> Vec<GitAsked> {
        self.state.lock().unwrap_or_else(|error| error.into_inner()).asked.clone()
    }
}
