use std::io::ErrorKind;
use std::path::PathBuf;

#[derive(Debug, Clone)]
pub enum ScriptedPath {
    File(Vec<u8>),
    Folder(Vec<PathBuf>),
    Link(PathBuf),
    Other,
    Refused(ErrorKind),
    Unreachable(ErrorKind),
}
