use super::push_refs_args::push_refs_args;
use crate::{PushCheck, RefPush, Revision, VcsError};

#[test]
fn push_refs_args_refuses_first_then_gives_leases_and_refspecs_in_order() {
    let a = "a".repeat(40);
    let b = "b".repeat(40);
    let push = |remote_ref: &str, local: Option<&str>, check: PushCheck| RefPush {
        local: local.map(|id| Revision(id.into())),
        remote_ref: remote_ref.into(),
        check,
    };
    let at = |id: &str| PushCheck::At(Revision(id.into()));
    let refused = |message: &str| Err(VcsError::Failed(message.into()));
    let all = [
        push("refs/heads/ff", Some(&a), PushCheck::FastForwardOnly),
        push("refs/heads/new", Some(&a), PushCheck::MustNotExist),
        push("refs/heads/at", Some(&b), at(&a)),
        push("refs/heads/gone", None, at(&b)),
    ];
    let expected: Vec<String> = [
        "push",
        "--porcelain",
        "--no-follow-tags",
        "--recurse-submodules=no",
        "--no-signed",
        "--force-with-lease=refs/heads/new:",
        &format!("--force-with-lease=refs/heads/at:{a}"),
        &format!("--force-with-lease=refs/heads/gone:{b}"),
        "--end-of-options",
        "origin",
        &format!("{a}:refs/heads/ff"),
        &format!("{a}:refs/heads/new"),
        &format!("{b}:refs/heads/at"),
        ":refs/heads/gone",
    ]
    .iter()
    .map(|arg| arg.to_string())
    .collect();
    let ok = push("refs/heads/ok", Some(&a), PushCheck::FastForwardOnly);
    let rows = [
        ("all", "origin", all.to_vec(), Ok(expected)),
        ("bad remote", "-x", all.to_vec(), refused("not a usable remote name")),
        ("short ref", "origin", vec![ok.clone(), push("main", Some(&a), PushCheck::MustNotExist)], refused("not a full ref name")),
        (
            "refspec syntax",
            "origin",
            vec![push("refs/heads/*", Some(&a), PushCheck::MustNotExist)],
            refused("ref name not usable in a refspec: refs/heads/*"),
        ),
        ("twice", "origin", vec![ok.clone(), ok], refused("ref given twice: refs/heads/ok")),
        (
            "fast-forward delete",
            "origin",
            vec![push("refs/heads/x", None, PushCheck::FastForwardOnly)],
            refused("a delete needs At: refs/heads/x"),
        ),
        (
            "must-not-exist delete",
            "origin",
            vec![push("refs/heads/x", None, PushCheck::MustNotExist)],
            refused("a delete needs At: refs/heads/x"),
        ),
        ("short local", "origin", vec![push("refs/heads/x", Some("abc"), PushCheck::MustNotExist)], refused("not a revision id")),
        ("short at", "origin", vec![push("refs/heads/x", None, at("abc"))], refused("not a revision id")),
    ];
    let mut failures = Vec::new();
    for (name, remote, pushes, answer) in rows {
        let actual = push_refs_args(remote, &pushes);
        if actual != answer {
            failures.push(format!("{name}: actual {actual:?}, expected {answer:?}"));
        }
    }
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}
