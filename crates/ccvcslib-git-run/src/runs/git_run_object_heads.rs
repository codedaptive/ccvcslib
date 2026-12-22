use crate::{git_reply_from, git_run_child, git_spawn};
use ccvcslib_data::{GitEnvPolicy, VcsError};
use ccvcslib_run_api::{reply_error, GitLimit, ObjectHeadsCut};
use std::io::{self, ErrorKind, Read};
use std::path::Path;
use std::process::{Output, Stdio};

const CHUNK: usize = 64 * 1024;

pub(crate) fn git_run_object_heads(
    cwd: &Path,
    args: &[&str],
    policy: GitEnvPolicy,
    env: &[(&str, Option<&str>)],
    input: Option<&[u8]>,
    limit: GitLimit,
    max_bytes: u64,
) -> Result<Vec<Vec<u8>>, VcsError> {
    let (child, slot) = git_spawn(cwd, args, policy, env, Stdio::piped())?;
    let (status, cut, stderr) = git_run_child(child, slot, cwd, args, input, limit, move |stdout| {
        read_heads(stdout, max_bytes)
    })?;
    if !status.success() {
        let output = Output { status, stdout: Vec::new(), stderr };
        return Err(reply_error(git_reply_from(Ok(output), args)));
    }
    cut?.finish()
}

fn read_heads(mut pipe: impl Read, max_bytes: u64) -> io::Result<Result<ObjectHeadsCut, VcsError>> {
    let mut chunk = vec![0; CHUNK];
    let mut cut = ObjectHeadsCut::new(max_bytes);
    let mut result = Ok(());
    loop {
        match pipe.read(&mut chunk) {
            Ok(0) => return Ok(result.map(|()| cut)),
            Ok(read) if result.is_ok() => result = cut.push(&chunk[..read]),
            Ok(_) => {}
            Err(error) if error.kind() == ErrorKind::Interrupted => {}
            Err(error) => return Err(error),
        }
    }
}
