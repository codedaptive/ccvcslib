//! `fetch_ref_args`: the arguments of `fetch_ref`'s one `git fetch`, or the refusal of its input.

use super::check_full_ref_name::check_full_ref_name;
use super::is_usable_remote::is_usable_remote;
use super::refspec_side_check::refspec_side_check;
use ccvcslib_data::VcsError;

/// `fetch <options> --end-of-options <remote> +<remote_ref>:<local_ref>`. Every refusal comes first, Failed with no
/// exit status, so git never runs on it: a remote `is_usable_remote` refuses ("not a usable remote name"), then
/// `remote_ref`, then `local_ref`, each through `check_full_ref_name` and `refspec_side_check`.
///
/// The write touches only the local ref it names (spec 5.1), whatever the configuration: `--no-tags` follows no tag,
/// `--no-write-fetch-head` writes no FETCH_HEAD, `--no-recurse-submodules` fetches no submodule,
/// `--no-auto-maintenance` starts no maintenance or gc after, `--no-prune` deletes nothing (an existing local ref
/// stays as it is on MissingSource), `--no-write-commit-graph` writes no commit-graph, and an empty `--refmap=` keeps
/// the remote's configured fetch refspec from writing `refs/remotes/<remote>/*`. The `+` forces the update (spec
/// 68). No `--update-head-ok`: a fetch into the checked-out branch stays git's own refusal.
pub fn fetch_ref_args(remote: &str, remote_ref: &str, local_ref: &str) -> Result<Vec<String>, VcsError> {
    if !is_usable_remote(remote) {
        return Err(VcsError::Failed("not a usable remote name".into()));
    }
    for name in [remote_ref, local_ref] {
        check_full_ref_name(name)?;
        refspec_side_check(name)?;
    }
    let options = [
        "fetch",
        "--no-tags",
        "--no-write-fetch-head",
        "--no-recurse-submodules",
        "--no-auto-maintenance",
        "--no-prune",
        "--no-write-commit-graph",
        "--refmap=",
        "--end-of-options",
        remote,
    ];
    let mut args: Vec<String> = options.iter().map(|arg| arg.to_string()).collect();
    args.push(format!("+{remote_ref}:{local_ref}"));
    Ok(args)
}
