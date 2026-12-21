// codechi:test zit

use std::fs;
use std::path::Path;

use crate::test_repo::{init_repo, TempDir};
use ccvcslib::{GitVcs, Revision, Vcs};

use crate::git_fixture::commit_all;

fn text_at(dir: &Path, revision: &Revision, path: &str) -> Option<String> {
    GitVcs::default().file_at_revision(dir, revision, path).unwrap()
}

#[test]
fn a_committed_file_is_its_exact_text_untrimmed() {
    let tmp = TempDir::new("vcs-far-exact");
    let repo = init_repo(&tmp.join("repo"));
    fs::write(repo.join("spaced.txt"), "  first\n\nlast  \n\n").unwrap();
    let revision = Revision(commit_all(&repo, "spaced"));
    assert_eq!(text_at(&repo, &revision, "README.md").as_deref(), Some("# fixture\n"));
    assert_eq!(text_at(&repo, &revision, "spaced.txt").as_deref(), Some("  first\n\nlast  \n\n"));
    assert_eq!(text_at(&repo, &revision, "no-such-file.txt"), None);
    fs::write(repo.join("untracked.txt"), "only on disk\n").unwrap();
    assert_eq!(text_at(&repo, &revision, "untracked.txt"), None);
}
