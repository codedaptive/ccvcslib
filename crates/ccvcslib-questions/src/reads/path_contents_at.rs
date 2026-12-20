use super::unhashed_content::unhashed_content;
use ccvcslib_data::{GitEnvPolicy, PathContent, VcsError};
use ccvcslib_run_api::{reply_text, GitFiles, GitLimit, GitRequest, GitRun};
use ccvcslib_text::{hash_ids_reply, path_from_bytes, stdin_path_line, GIT_ENV_STORED, GIT_READ_CONFIG, GIT_READ_ENV};
use std::path::Path;

pub(crate) fn path_contents_at(
    run: &impl GitRun,
    files: &impl GitFiles,
    policy: GitEnvPolicy,
    top: &Path,
    paths: &[&[u8]],
) -> Result<Vec<PathContent>, VcsError> {
    let mut answers = paths
        .iter()
        .map(|path| Ok(unhashed_content(files, &top.join(path_from_bytes(path)?))))
        .collect::<Result<Vec<Option<PathContent>>, VcsError>>()?;
    let count = answers.iter().filter(|answer| answer.is_none()).count();
    if count > 0 {
        let input: Vec<u8> = paths
            .iter()
            .zip(&answers)
            .filter(|(_, answer)| answer.is_none())
            .flat_map(|(path, _)| stdin_path_line(path))
            .collect();
        let reply = run.reply(&GitRequest {
            cwd: top.into(),
            args: GIT_READ_CONFIG.into_iter().chain(["hash-object", "--stdin-paths"]).map(Into::into).collect(),
            policy,
            env: GIT_ENV_STORED.into_iter().chain(GIT_READ_ENV)
                .map(|(k, v)| (k.into(), v.map(Into::into))).collect(),
            stdin: Some(input),
            limit: GitLimit::Bounded,
            control: None,
        })?;
        let mut ids = hash_ids_reply(&reply_text(reply)?, count)?.into_iter();
        for answer in answers.iter_mut().filter(|answer| answer.is_none()) {
            *answer = ids.next().map(PathContent::Id);
        }
    }
    Ok(answers.into_iter().flatten().collect())
}
