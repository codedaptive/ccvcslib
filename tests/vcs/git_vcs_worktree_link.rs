// codechi:test zit

use crate::test_repo::{add_worktree, init_repo, TempDir};
use ccvcslib::{GitVcs, Vcs, WorktreeLink};

#[test]
fn worktree_link_answers_own_entry() {
    let tmp = TempDir::new("vcs-worktree-link");
    let repo = init_repo(&tmp.join("repo"));
    let linked = tmp.join("linked");
    add_worktree(&repo, &linked);
    let common = repo.join(".git");
    let admin = common.join("worktrees/linked");
    for (dir, expected) in [
        (&repo, WorktreeLink::Folder),
        (&linked, WorktreeLink::Linked { admin: admin.clone(), common: Some(common) }),
    ] {
        assert_eq!(GitVcs::default().worktree_link(dir), Ok(expected), "{}", dir.display());
    }
    std::fs::remove_dir_all(&admin).unwrap();
    assert_eq!(GitVcs::default().worktree_link(&linked), Ok(WorktreeLink::Linked {
        admin, common: None,
    }), "removed admin");
}
