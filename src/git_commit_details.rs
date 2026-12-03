//! `git_commit_details`: what one commit stores, read from the object itself and from git's own split of its persons.

use super::check_full_revision_id::check_full_revision_id;
use super::git_env_stored::GIT_ENV_STORED;
use super::git_limit::GitLimit;
use super::git_read_config::GIT_READ_CONFIG;
use super::git_read_env::GIT_READ_ENV;
use super::git_run_with_input::git_run_with_input;
use super::parse_commit_details::parse_commit_details;
use super::reply_bytes::reply_bytes;
use super::{CommitDetails, GitEnvPolicy, Revision, VcsError};
use std::path::Path;

/// Two git runs in `dir`, read by `parse_commit_details`. `git cat-file --batch` given `<commit>\n` gives the object's
/// type and stored bytes, so an id naming a tag or tree is Failed("not a commit") rather than peeled, and, with no
/// `encoding` header or one naming UTF-8, the message is the stored one; headers running to the end of the object
/// give an empty message whatever the encoding. Only for a commit with newline-terminated headers, a tree, an author
/// and a committer, `git log -1 --no-walk` gives git's own split of the author and committer lines (a lenient line
/// read as git reads it; `--date=raw`) and, for an `encoding` header naming another encoding, the persons re-encoded
/// to UTF-8, and with a blank line the message too (`--encoding=UTF-8`; an encoding git does not know leaves the
/// bytes as stored). With such a header and a blank line, a stored message holding a NUL byte is
/// Failed("commit message holds a NUL byte") before the log run, since `%B` stops at a NUL. `--no-use-mailmap`,
/// `--no-show-signature` and `--no-color` keep user config out of the answer; the trailing `--` keeps a file named
/// like the id from making the id ambiguous. `commit` must be a full id
/// (`is_full_revision_id`), else Failed("not a revision id") before git runs. Both runs are Bounded, with
/// `GIT_READ_CONFIG` (`-c diff.autoRefreshIndex=false`) before the subcommand, `GIT_ENV_STORED` and `GIT_READ_ENV`, so
/// the object is the stored one, never a replace ref's or a graft's.
pub(crate) fn git_commit_details(policy: GitEnvPolicy, dir: &Path, commit: &Revision) -> Result<CommitDetails, VcsError> {
    check_full_revision_id(commit)?;
    let input = format!("{}\n", commit.0);
    let args = [GIT_READ_CONFIG.as_slice(), &["cat-file", "--batch"]].concat();
    let reply = git_run_with_input(dir, &args, policy, &[GIT_ENV_STORED.as_slice(), &GIT_READ_ENV].concat(), Some(input.as_bytes()), GitLimit::Bounded);
    let log_args = [
        GIT_READ_CONFIG.as_slice(),
        &[
            "log",
            "-1",
            "--no-walk",
            "--encoding=UTF-8",
            "--no-use-mailmap",
            "--no-show-signature",
            "--no-color",
            "--date=raw",
            "--format=format:%an%n%ae%n%ad%n%cn%n%ce%n%cd%n%n%B",
            &commit.0,
            "--",
        ],
    ]
    .concat();
    parse_commit_details(&reply_bytes(reply)?, commit, || {
        reply_bytes(git_run_with_input(dir, &log_args, policy, &[GIT_ENV_STORED.as_slice(), &GIT_READ_ENV].concat(), None, GitLimit::Bounded))
    })
}
