use super::ScriptedGitFiles;
use std::path::PathBuf;

impl ScriptedGitFiles {
    pub fn with_cwd(self, path: PathBuf) -> Self {
        Self { cwd: path, ..self }
    }
}
