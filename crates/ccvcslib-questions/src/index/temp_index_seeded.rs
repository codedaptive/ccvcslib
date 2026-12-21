use crate::TempIndex;
use ccvcslib_data::{GitEnvPolicy, VcsError};
use ccvcslib_run_api::{reply_utf8_line, GitFiles, GitLimit, GitRequest, GitRun};
use ccvcslib_text::{GIT_ENV_STORED, GIT_READ_CONFIG};
use std::path::Path;

impl<'a, F: GitFiles> TempIndex<'a, F> {
    pub(crate) fn seeded(
        run: &impl GitRun,
        files: &'a F,
        policy: GitEnvPolicy,
        dir: &Path,
        env: &[(&str, Option<&str>)],
    ) -> Result<TempIndex<'a, F>, VcsError> {
        let read = ["rev-parse", "--path-format=absolute", "--git-path", "index"];
        let args = [GIT_READ_CONFIG.as_slice(), &read].concat();
        let env = [GIT_ENV_STORED.as_slice(), env].concat();
        let reply = run.reply(&GitRequest::new(dir, &args, policy, &env, None, GitLimit::Bounded))?;
        let real = reply_utf8_line(reply)?;
        let temp = Self::make(files)?;
        match files.copy(Path::new(&real), temp.path()) {
            Ok(_) => Ok(temp),
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => Ok(temp),
            Err(error) => Err(VcsError::Failed(
                format!("cannot copy the index {real} to {}: {error}", temp.path().display()).into(),
            )),
        }
    }
}
