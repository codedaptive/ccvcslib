// codechi:test zut
use super::fetch_ref_args::fetch_ref_args;
use ccvcslib_data::VcsError;

#[test]
fn fetch_ref_args_refuses_first_then_names_one_forced_refspec() {
    let refused = |message: &str| Err(VcsError::Failed(message.into()));
    let args = [
        "fetch",
        "--no-tags",
        "--no-write-fetch-head",
        "--no-recurse-submodules",
        "--no-auto-maintenance",
        "--no-prune",
        "--no-write-commit-graph",
        "--refmap=",
        "--end-of-options",
        "origin",
        "+refs/heads/a:refs/heads/b",
    ];
    let rows = [
        ("origin", "refs/heads/a", "refs/heads/b", Ok(args.iter().map(|arg| arg.to_string()).collect())),
        ("", "refs/heads/a", "refs/heads/b", refused("not a usable remote name")),
        ("--upload-pack=x", "refs/heads/a", "refs/heads/b", refused("not a usable remote name")),
        ("-o", "main", "main", refused("not a usable remote name")),
        ("origin", "main", "refs/heads/b", refused("not a full ref name")),
        ("origin", "refs/heads/a:refs/heads/c", "main", refused("ref name not usable in a refspec: refs/heads/a:refs/heads/c")),
        ("origin", "refs/heads/a", "main", refused("not a full ref name")),
        ("origin", "refs/heads/a", "refs/heads/*", refused("ref name not usable in a refspec: refs/heads/*")),
    ];
    for (remote, remote_ref, local_ref, answer) in rows {
        assert_eq!(fetch_ref_args(remote, remote_ref, local_ref), answer, "{remote:?} {remote_ref:?} {local_ref:?}");
    }
}
