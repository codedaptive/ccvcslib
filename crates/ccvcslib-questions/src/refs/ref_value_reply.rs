//! `ref_value_reply`: a `show-ref --verify` reply for one ref read as the id it points at, or none.

use ccvcslib_run_api::GitReply;
use ccvcslib_text::parse_ref_values;
use ccvcslib_run_api::reply_error;
use ccvcslib_data::{Revision, VcsError};

/// A success must be exactly one `<id> <name>` line naming `name` (a symbolic ref prints its target's id under the
/// name asked): Some(id); any other success is Failed. Exit 128 with stderr exactly `fatal: '<name>' - not a valid
/// ref` is None: git answers an absent ref so, and a corrupt one the same way, so the two read alike (seen on git
/// 2.56.0, the version the tests ran on). Every git run has `LC_ALL=C` (`git_env_sets`), so the line is git's English
/// one in any locale. Any other reply (not a repository, git's other errors) is the error `reply_error` reads from
/// it, never None.
pub(crate) fn ref_value_reply(reply: GitReply, name: &str) -> Result<Option<Revision>, VcsError> {
    match reply {
        GitReply::Ok(stdout) => match parse_ref_values(&stdout, ' ')?.as_slice() {
            [found] if found.name == name => Ok(Some(found.id.clone())),
            _ => Err(VcsError::Failed(format!("not one show-ref line for {name:?}").into())),
        },
        GitReply::Exit { status: Some(128), stderr, .. }
            if stderr == format!("fatal: '{name}' - not a valid ref\n") =>
        {
            Ok(None)
        }
        other => Err(reply_error(other)),
    }
}
