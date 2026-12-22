// codechi:test zut
use super::ref_lock_paths::ref_lock_paths;
use std::path::{Path, PathBuf};

/// One case: its name, the own and shared store folders, `index`, the refs, `shallow`, `config`, `config_worktree`,
/// and the lock files.
type Row<'a> = (&'a str, &'a str, &'a str, bool, &'a [&'a str], bool, bool, bool, &'a [&'a str]);

#[test]
fn ref_lock_paths_names_each_lock_once_in_order() {
    let main = "/r/.git";
    let linked = "/r/.git/worktrees/wt";
    let rows: [Row; 13] = [
        (
            "main worktree: index, branch, HEAD",
            main,
            main,
            true,
            &["refs/heads/a", "HEAD"],
            false,
            false,
            false,
            &["/r/.git/index.lock", "/r/.git/refs/heads/a.lock", "/r/.git/HEAD.lock", "/r/.git/packed-refs.lock"],
        ),
        (
            "linked worktree: index and HEAD own, branch shared",
            linked,
            main,
            true,
            &["HEAD", "refs/heads/a"],
            false,
            false,
            false,
            &[
                "/r/.git/worktrees/wt/index.lock",
                "/r/.git/worktrees/wt/HEAD.lock",
                "/r/.git/refs/heads/a.lock",
                "/r/.git/packed-refs.lock",
            ],
        ),
        (
            "refs/bisect/ is own",
            linked,
            main,
            false,
            &["refs/bisect/bad"],
            false,
            false,
            false,
            &["/r/.git/worktrees/wt/refs/bisect/bad.lock", "/r/.git/packed-refs.lock"],
        ),
        (
            "refs/worktree/ is own",
            linked,
            main,
            false,
            &["refs/worktree/x"],
            false,
            false,
            false,
            &["/r/.git/worktrees/wt/refs/worktree/x.lock", "/r/.git/packed-refs.lock"],
        ),
        (
            "refs/rewritten/ is own",
            linked,
            main,
            false,
            &["refs/rewritten/onto"],
            false,
            false,
            false,
            &["/r/.git/worktrees/wt/refs/rewritten/onto.lock", "/r/.git/packed-refs.lock"],
        ),
        (
            "packed-refs once for several refs",
            linked,
            main,
            false,
            &["refs/heads/a", "refs/tags/v1"],
            false,
            false,
            false,
            &["/r/.git/refs/heads/a.lock", "/r/.git/refs/tags/v1.lock", "/r/.git/packed-refs.lock"],
        ),
        (
            "fetch: ref and shallow",
            main,
            main,
            false,
            &["refs/remotes/origin/a"],
            true,
            false,
            false,
            &["/r/.git/refs/remotes/origin/a.lock", "/r/.git/packed-refs.lock", "/r/.git/shallow.lock"],
        ),
        ("nothing asked", linked, main, false, &[], false, false, false, &[]),
        ("config, main worktree: in common", main, main, false, &[], false, true, false, &["/r/.git/config.lock"]),
        ("config, linked worktree: in common", linked, main, false, &[], false, true, false, &["/r/.git/config.lock"]),
        (
            "config.worktree alone, linked worktree: in own",
            linked,
            main,
            false,
            &[],
            false,
            false,
            true,
            &["/r/.git/worktrees/wt/config.worktree.lock"],
        ),
        (
            "config and config.worktree: config.worktree last, in own",
            linked,
            main,
            false,
            &[],
            false,
            true,
            true,
            &["/r/.git/config.lock", "/r/.git/worktrees/wt/config.worktree.lock"],
        ),
        (
            "a ref given twice is named once",
            main,
            main,
            false,
            &["refs/heads/a", "refs/heads/a"],
            false,
            false,
            false,
            &["/r/.git/refs/heads/a.lock", "/r/.git/packed-refs.lock"],
        ),
    ];
    for (name, own, common, index, refs, shallow, config, config_worktree, expected) in rows {
        let refs: Vec<String> = refs.iter().map(|r| r.to_string()).collect();
        let expected: Vec<PathBuf> = expected.iter().map(PathBuf::from).collect();
        let paths = ref_lock_paths(Path::new(own), Path::new(common), index, &refs, shallow, config, config_worktree);
        assert_eq!(paths, expected, "{name}");
    }
}
