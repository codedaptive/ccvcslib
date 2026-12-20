use super::ScriptedGitFiles;
use crate::ScriptedPath;
use std::io::{self, ErrorKind};
use std::path::Path;

impl ScriptedGitFiles {
    pub(super) fn lookup(&self, path: &Path, follow: bool) -> io::Result<&ScriptedPath> {
        self.asked.lock().unwrap_or_else(|error| error.into_inner()).push(path.to_owned());
        let mut current = path;
        for _ in 0..=self.paths.len() {
            match self.paths.get(current).ok_or(ErrorKind::NotFound)? {
                ScriptedPath::Link(target) if follow => current = target,
                entry => return Ok(entry),
            }
        }
        Err(io::Error::other("link cycle"))
    }
}
