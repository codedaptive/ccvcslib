use std::path::PathBuf;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum GitFilesAsked {
    ReadBytes(PathBuf),
    ReadDir(PathBuf),
    Kind(PathBuf, bool),
    Exists(PathBuf),
    Home,
    Write(PathBuf, Vec<u8>),
    Copy(PathBuf, PathBuf),
    Rename(PathBuf, PathBuf),
    CreateNew(PathBuf),
    RemoveFile(PathBuf),
    CreateDir(PathBuf),
    RemoveDirAll(PathBuf),
    TempDir,
    FreshName(PathBuf, String),
    Absolute(PathBuf),
    Canonical(PathBuf),
}
