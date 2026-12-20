//! `push_refs_args`: the arguments of `push_refs`' one `git push`, or the refusal of its input.

use super::check_full_ref_name::check_full_ref_name;
use super::check_full_revision_id::check_full_revision_id;
use super::is_usable_remote::is_usable_remote;
use super::refspec_side_check::refspec_side_check;
use ccvcslib_data::{PushCheck, RefPush, VcsError};
use std::collections::HashSet;

/// `push --porcelain <options> <leases> --end-of-options <remote> <refspecs>`: one run to the remote by its name for
/// every push (spec 69), with `--atomic` last among the options when `atomic` (spec 69a: all or none). Every
/// refusal comes first, Failed with no exit status, so git never runs on it: a remote `is_usable_remote` refuses ("not
/// a usable remote name"), then for each push in order its `remote_ref` through `check_full_ref_name` and
/// `refspec_side_check`, a ref given twice ("ref given twice: <name>"), a delete not under At ("a delete needs At:
/// <name>"), then its `local` and its `At` id through `check_full_revision_id`.
///
/// `--no-follow-tags`, `--recurse-submodules=no` and `--no-signed` keep configuration from widening the write (spec
/// 5.1): `push.followTags` pushing tags, `push.recurseSubmodules` pushing other repositories, `push.gpgSign` starting
/// gpg. No `--no-verify`: git runs the pre-push hook (spec 5.2). One lease per push: `--force-with-lease=<ref>:`
/// (empty: must not exist) for MustNotExist, `--force-with-lease=<ref>:<id>` for At, none for FastForwardOnly, which
/// is never forced. One refspec per push: `<id>:<ref>`, or `:<ref>` to delete.
pub fn push_refs_args(remote: &str, pushes: &[RefPush], atomic: bool) -> Result<Vec<String>, VcsError> {
    if !is_usable_remote(remote) {
        return Err(VcsError::Failed("not a usable remote name".into()));
    }
    let mut seen = HashSet::new();
    for push in pushes {
        check_push(push, &mut seen)?;
    }
    let options = ["push", "--porcelain", "--no-follow-tags", "--recurse-submodules=no", "--no-signed"];
    let mut args: Vec<String> = options.iter().map(|arg| arg.to_string()).collect();
    args.extend(atomic.then(|| "--atomic".to_string()));
    args.extend(pushes.iter().filter_map(lease));
    args.extend(["--end-of-options".to_string(), remote.to_string()]);
    args.extend(pushes.iter().map(|push| {
        let id = push.local.as_ref().map_or("", |id| id.0.as_str());
        format!("{id}:{}", push.remote_ref)
    }));
    Ok(args)
}

/// The refusal of one push, if any, in the order the doc of `push_refs_args` gives; `seen` holds the refs before it.
fn check_push<'a>(push: &'a RefPush, seen: &mut HashSet<&'a str>) -> Result<(), VcsError> {
    let name = push.remote_ref.as_str();
    check_full_ref_name(name)?;
    refspec_side_check(name)?;
    if !seen.insert(name) {
        return Err(VcsError::Failed(format!("ref given twice: {name}").into()));
    }
    if push.local.is_none() && !matches!(push.check, PushCheck::At(_)) {
        return Err(VcsError::Failed(format!("a delete needs At: {name}").into()));
    }
    if let Some(local) = &push.local {
        check_full_revision_id(local)?;
    }
    if let PushCheck::At(expected) = &push.check {
        check_full_revision_id(expected)?;
    }
    Ok(())
}

/// The `--force-with-lease` option of one push, None for FastForwardOnly.
fn lease(push: &RefPush) -> Option<String> {
    match &push.check {
        PushCheck::FastForwardOnly => None,
        PushCheck::MustNotExist => Some(format!("--force-with-lease={}:", push.remote_ref)),
        PushCheck::At(expected) => Some(format!("--force-with-lease={}:{}", push.remote_ref, expected.0)),
    }
}
