// codechi:test zit
//! The working copy's own .git entry, including half-removed worktrees.

use crate::test_repo::{add_worktree, init_repo, TempDir};
use ccvcslib::{GitVcs, Vcs, WorktreeLink};

#[test]
fn worktree_link_answers_own_entry() {
    let tmp = TempDir::new("vcs-worktree-link");
    let repo = init_repo(&tmp.join("repo"));
    let linked = tmp.join("linked");
    add_worktree(&repo, &linked);
    // Not canonicalized: the answer is git's text joined to `dir` (spec question 82), and on Windows canonicalize
    // adds a `\\?\` the answer never has; `TempDir` is already canonical.
    let common = repo.join(".git");
    let admin = common.join("worktrees/linked");
    let absent = tmp.join("absent");
    std::fs::create_dir(&absent).unwrap();
    let other = tmp.join("other");
    std::fs::create_dir(&other).unwrap();
    std::fs::write(other.join(".git"), "not a gitdir\n").unwrap();
    for (dir, expected) in [
        (&repo, WorktreeLink::Folder),
        (&linked, WorktreeLink::Linked { admin: admin.clone(), common: Some(common.clone()) }),
        (&absent, WorktreeLink::Absent),
        (&other, WorktreeLink::Unknown),
    ] {
        assert_eq!(GitVcs::default().worktree_link(dir), Ok(expected), "{}", dir.display());
    }
    std::fs::remove_dir_all(&admin).unwrap();
    assert_eq!(GitVcs::default().worktree_link(&linked), Ok(WorktreeLink::Linked {
        admin: admin.clone(), common: None,
    }), "removed admin");

    #[cfg(unix)]
    {
        use std::os::unix::fs::symlink;
        let dangling = tmp.join("dangling");
        std::fs::create_dir(&dangling).unwrap();
        symlink("missing", dangling.join(".git")).unwrap();
        assert_eq!(GitVcs::default().worktree_link(&dangling), Ok(WorktreeLink::Unknown), "dangling");

        let physical = tmp.join("physical");
        std::fs::create_dir_all(physical.join("child")).unwrap();
        let alias = tmp.join("alias");
        symlink(&physical, &alias).unwrap();
        std::fs::write(physical.join("child/.git"), "gitdir: ../admin\n").unwrap();
        assert_eq!(GitVcs::default().worktree_link(&alias.join("child")), Ok(WorktreeLink::Linked {
            admin: alias.join("admin"), common: None,
        }), "relative target resolved by name, not through the parent symlink");
    }
}
