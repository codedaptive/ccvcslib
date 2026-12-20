use super::ScriptedGitFiles;
use crate::GitFilesAsked;

impl ScriptedGitFiles {
    pub(super) fn record(&self, call: GitFilesAsked) {
        self.asked.lock().unwrap_or_else(|error| error.into_inner()).push(call);
    }
}
