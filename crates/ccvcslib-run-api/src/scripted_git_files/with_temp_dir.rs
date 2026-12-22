use super::ScriptedGitFiles;
use std::path::PathBuf;

impl ScriptedGitFiles {
    pub fn with_temp_dir(self, path: PathBuf) -> Self {
        Self { temp_dir: path, ..self }
    }
}
