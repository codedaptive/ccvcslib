// codechi:test zit

use std::fs;

use crate::test_repo::{init_repo, TempDir};
use ccvcslib::{GitVcs, PathContent, UncommittedPath, Vcs};

use crate::git_fixture::git_out;

fn entry(path: &str, content: PathContent) -> UncommittedPath {
    UncommittedPath { path: path.as_bytes().to_vec(), content }
}

#[test]
fn uncommitted_paths_from_a_subfolder_lists_only_its_paths_relative_to_the_top() {
    let tmp = TempDir::new("vcs-uncommitted-subfolder");
    let repo = init_repo(&tmp.join("repo"));
    fs::write(repo.join("README.md"), "# changed\n").unwrap();
    fs::write(repo.join("src/deep/sub/leaf.ts"), "export const leaf = 2;\n").unwrap();
    fs::write(repo.join("src/deep/x.ts"), "export const x = 1;\n").unwrap();
    let leaf = PathContent::Id(git_out(&repo, &["hash-object", "src/deep/sub/leaf.ts"]));
    let x = PathContent::Id(git_out(&repo, &["hash-object", "src/deep/x.ts"]));
    assert_eq!(
        GitVcs::default().uncommitted_paths(&repo.join("src/deep")),
        Ok(vec![entry("src/deep/sub/leaf.ts", leaf), entry("src/deep/x.ts", x)])
    );
}
