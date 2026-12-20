//! `path_contents_at`: what the working tree holds at each path below a top level, in one batched hash-object call.

use ccvcslib_text::GIT_ENV_STORED;
use ccvcslib_run_api::GitLimit;
use ccvcslib_text::GIT_READ_CONFIG;
use ccvcslib_text::GIT_READ_ENV;
use ccvcslib_git_run::git_run_with_input;
use ccvcslib_text::hash_ids_reply;
use ccvcslib_text::path_from_bytes;
use ccvcslib_run_api::reply_text;
use ccvcslib_text::stdin_path_line;
use ccvcslib_git_run::unhashed_content;
use ccvcslib_data::{GitEnvPolicy, PathContent, VcsError};
use std::path::Path;

/// For each of `paths` (raw bytes, relative to `top`), in the order given: Missing or Folder as `unhashed_content`
/// finds it at `top` joined with the path, else the id `git hash-object --stdin-paths` prints for it, run at `top`
/// with every such path sent C-quoted (`stdin_path_line`), the ids matched by `hash_ids_reply`'s count check. No git
/// runs when no path needs hashing, so empty `paths` runs none. Bounded, with `GIT_READ_CONFIG` before `hash-object`,
/// `GIT_ENV_STORED` and `GIT_READ_ENV`, as every read runs. A file hash-object cannot read makes it exit non-zero,
/// which is Failed for the whole answer (the fork's null hash), as is, off unix, a path whose bytes are not UTF-8
/// (`path_from_bytes`), before any git runs. The fork's `lstatSync` step and hash-object call (4fdda779
/// src/extensions/host/fresh/checkpoint.ts:203-219).
pub(crate) fn path_contents_at(
    policy: GitEnvPolicy,
    top: &Path,
    paths: &[&[u8]],
) -> Result<Vec<PathContent>, VcsError> {
    let mut answers = paths
        .iter()
        .map(|path| Ok(unhashed_content(&top.join(path_from_bytes(path)?))))
        .collect::<Result<Vec<Option<PathContent>>, VcsError>>()?;
    let count = answers.iter().filter(|answer| answer.is_none()).count();
    if count > 0 {
        let input: Vec<u8> = paths
            .iter()
            .zip(&answers)
            .filter(|(_, answer)| answer.is_none())
            .flat_map(|(path, _)| stdin_path_line(path))
            .collect();
        let args = [GIT_READ_CONFIG.as_slice(), &["hash-object", "--stdin-paths"]].concat();
        let env = [GIT_ENV_STORED.as_slice(), &GIT_READ_ENV].concat();
        let reply = git_run_with_input(top, &args, policy, &env, Some(&input), GitLimit::Bounded);
        // hash_ids_reply gave exactly `count` ids, one for each answer still None, so every answer is filled.
        let mut ids = hash_ids_reply(&reply_text(reply)?, count)?.into_iter();
        for answer in answers.iter_mut().filter(|answer| answer.is_none()) {
            *answer = ids.next().map(PathContent::Id);
        }
    }
    Ok(answers.into_iter().flatten().collect())
}
