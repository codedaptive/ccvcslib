use crate::GitReply;
use ccvcslib_data::VcsError;
use std::path::PathBuf;
use std::process::{ExitStatus, Output};

#[derive(Debug)]
pub enum GitScripted {
    Reply(Result<GitReply, VcsError>),
    Output(Result<Output, VcsError>),
    Counted(Result<(ExitStatus, u64, Vec<u8>), VcsError>),
    Batch(Result<Vec<u8>, VcsError>),
    LockPaths(Result<Vec<PathBuf>, VcsError>),
    Armed(bool),
    LocksLeft(Vec<PathBuf>),
    Program(Result<PathBuf, VcsError>),
}
