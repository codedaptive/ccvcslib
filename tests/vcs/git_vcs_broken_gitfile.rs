// codechi:test zit

use ccvcslib::{GitVcs, Revision, Vcs, VcsError};

use crate::git_fixture::git_out;
use crate::test_repo::{git, init_repo, TempDir};

#[test]
fn broken_gitfile_is_not_a_working_copy() {
    let tmp = TempDir::new("broken-gitfile");
    let repo = init_repo(&tmp.path.join("repo")).canonicalize().unwrap();
    git(&repo, &["branch", "-M", "main"]);
    let tree = Revision(git_out(&repo, &["rev-parse", "HEAD^{tree}"]));
    let broken = repo.join("broken");
    std::fs::create_dir(&broken).unwrap();
    std::fs::write(broken.join(".git"), format!("gitdir: {}\n", repo.join("missing-gitdir").display())).unwrap();
    let folder = broken.join("..").join("broken");
    let vcs = GitVcs::default();

    for (call, result) in [
        ("working_copy_changes", vcs.working_copy_changes(&folder).map(|_| ())),
        ("tree_with_paths", vcs.tree_with_paths(&folder, &tree, &tree, &[]).map(|_| ())),
        ("set_index", vcs.set_index(&folder, &tree)),
        ("refs_under", vcs.refs_under(&folder, "").map(|_| ())),
    ] {
        assert_eq!(result, Err(VcsError::NotAWorkingCopy), "{call}");
    }
}
