use super::ScriptedGitRun;
use crate::{GitAsked, GitScripted};

impl ScriptedGitRun {
    pub(super) fn next(&self, request: GitAsked) -> Option<GitScripted> {
        let mut state = self.state.lock().unwrap_or_else(|error| error.into_inner());
        state.asked.push(request);
        state.answers.pop_front()
    }
}
