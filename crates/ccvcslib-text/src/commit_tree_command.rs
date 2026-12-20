//! `commit_tree_command`: the arguments and environment of one `git commit-tree` run, signed or not.
//!
//! Its args and env are read by commit_tree_command_tests.rs; what git records from them is proved by
//! tests/vcs/git_vcs_object_writes.rs and tests/vcs/git_vcs_signed_commits.rs.

use super::git_env_stored::GIT_ENV_STORED;
use super::git_person_vars::GIT_PERSON_VARS;
use super::person_env::person_env;
use ccvcslib_data::{Person, Revision, VcsError};

/// The run's environment pairs: a name, and its value or None to remove it.
type CommitTreeEnv<'a> = Vec<(&'static str, Option<&'a str>)>;

/// The args `commit-tree <sign> -p <parent>... -F - --end-of-options <tree>`, `<sign>` `-S` when `sign` (git takes
/// its configured key, format and program, as `git commit` does; section 27) else `--no-gpg-sign`, and the env
/// `GIT_ENV_STORED` then `author`'s and `committer`'s `person_env` pairs (a given person's name, email and date set,
/// an absent one's removed). A person `person_env` refuses is its Failed.
pub fn commit_tree_command<'a>(
    tree: &'a Revision,
    parents: &'a [Revision],
    author: Option<&'a Person>,
    committer: Option<&'a Person>,
    sign: bool,
) -> Result<(Vec<&'a str>, CommitTreeEnv<'a>), VcsError> {
    let [author_vars, committer_vars] = GIT_PERSON_VARS;
    let (author, committer) = (person_env(author_vars, author)?, person_env(committer_vars, committer)?);
    let env = [GIT_ENV_STORED.as_slice(), &author, &committer].concat();
    let mut args = vec!["commit-tree", if sign { "-S" } else { "--no-gpg-sign" }];
    for parent in parents {
        args.extend(["-p", parent.0.as_str()]);
    }
    args.extend(["-F", "-", "--end-of-options", tree.0.as_str()]);
    Ok((args, env))
}
