// codechi:test zut
use super::push_refs_args::push_refs_args;
use ccvcslib_data::{PushCheck, RefPush, Revision, VcsError};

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
    let atomic: Vec<String> = [
        "push",
        "--porcelain",
        "--no-follow-tags",
        "--recurse-submodules=no",
        "--no-signed",
        "--atomic",
        "--force-with-lease=refs/heads/new:",
        "--end-of-options",
        "origin",
        &format!("{a}:refs/heads/ok"),
        &format!("{a}:refs/heads/new"),
    ]
    .iter()
    .map(|arg| arg.to_string())
    .collect();
    let atomic_pushes = vec![ok.clone(), push("refs/heads/new", Some(&a), PushCheck::MustNotExist)];
    let rows = [
        ("all", "origin", all.to_vec(), false, Ok(expected)),
        ("atomic", "origin", atomic_pushes.clone(), true, Ok(atomic)),
        ("atomic refused", "-x", atomic_pushes, true, refused("not a usable remote name")),
        ("bad remote", "-x", all.to_vec(), false, refused("not a usable remote name")),
        ("short ref", "origin", vec![ok.clone(), push("main", Some(&a), PushCheck::MustNotExist)], false, refused("not a full ref name")),
        (
            "refspec syntax",
            "origin",
            vec![push("refs/heads/*", Some(&a), PushCheck::MustNotExist)],
            false,
            refused("ref name not usable in a refspec: refs/heads/*"),
        ),
        ("twice", "origin", vec![ok.clone(), ok], false, refused("ref given twice: refs/heads/ok")),
        (
            "fast-forward delete",
            "origin",
            vec![push("refs/heads/x", None, PushCheck::FastForwardOnly)],
            false,
            refused("a delete needs At: refs/heads/x"),
        ),
        (
            "must-not-exist delete",
            "origin",
            vec![push("refs/heads/x", None, PushCheck::MustNotExist)],
            false,
            refused("a delete needs At: refs/heads/x"),
        ),
        ("short local", "origin", vec![push("refs/heads/x", Some("abc"), PushCheck::MustNotExist)], false, refused("not a revision id")),
        ("short at", "origin", vec![push("refs/heads/x", None, at("abc"))], false, refused("not a revision id")),
    ];
    let mut failures = Vec::new();
    for (name, remote, pushes, atomic, answer) in rows {
        let actual = push_refs_args(remote, &pushes, atomic);
        if actual != answer {
            failures.push(format!("{name}: actual {actual:?}, expected {answer:?}"));
        }
    }
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}
