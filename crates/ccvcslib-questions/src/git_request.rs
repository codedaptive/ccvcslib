use ccvcslib_data::GitEnvPolicy;
use ccvcslib_run_api::{GitLimit, GitRequest};
use std::ffi::OsStr;
use std::path::Path;

pub(crate) fn git_request<S: AsRef<OsStr>>(
    dir: &Path,
    args: &[S],
    policy: GitEnvPolicy,
    env: &[(&str, Option<&str>)],
    stdin: Option<&[u8]>,
    limit: GitLimit,
) -> GitRequest {
    GitRequest {
        cwd: dir.to_path_buf(),
        args: args.iter().map(|arg| arg.as_ref().to_os_string()).collect(),
        policy,
        env: env.iter().map(|(key, value)| ((*key).to_owned(), value.map(str::to_owned))).collect(),
        stdin: stdin.map(<[u8]>::to_vec),
        limit,
        control: None,
    }
}
