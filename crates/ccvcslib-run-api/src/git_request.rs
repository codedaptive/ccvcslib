use crate::GitLimit;
use ccvcslib_data::{CallControl, GitEnvPolicy};
use std::ffi::OsString;
use std::path::PathBuf;

mod new;
#[cfg(test)]
mod new_tests;

#[derive(Debug, Clone)]
pub struct GitRequest {
    pub cwd: PathBuf,
    pub args: Vec<OsString>,
    pub policy: GitEnvPolicy,
    pub env: Vec<(String, Option<String>)>,
    pub stdin: Option<Vec<u8>>,
    pub limit: GitLimit,
    pub control: Option<CallControl>,
}
