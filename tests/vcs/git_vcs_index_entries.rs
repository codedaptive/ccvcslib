// codechi:test zut
//! The whole index's paths, kinds, object ids and stages from real git.

use std::fs;

use ccvcslib::{GitVcs, IndexEntry, Revision, RevisionEntryKind, Vcs};
use crate::git_fixture::{commit_all, git_out};
use crate::test_repo::{git, init_repo, TempDir};

fn entry(path: &str, kind: RevisionEntryKind, id: String, stage: u8) -> IndexEntry {
    IndexEntry { path: path.into(), kind, id: Revision(id), stage }
}

#[test]
fn index_entries_lists_kinds_and_ids_from_below_the_root() {
    let tmp = TempDir::new("index-entry-kinds");
    let repo = init_repo(&tmp.join("repo"));
    let nested = init_repo(&tmp.join("nested"));
    fs::write(repo.join("run.sh"), "echo run\n").unwrap();
    git(&repo, &["add", "run.sh"]);
    git(&repo, &["update-index", "--chmod=+x", "run.sh"]);
    fs::write(repo.join("link-blob"), "target").unwrap();
    let link = git_out(&repo, &["hash-object", "-w", "link-blob"]);
    fs::remove_file(repo.join("link-blob")).unwrap();
    git(&repo, &["update-index", "--add", "--cacheinfo", &format!("120000,{link},link")]);
    let commit = git_out(&nested, &["rev-parse", "HEAD"]);
    git(&repo, &["update-index", "--add", "--cacheinfo", &format!("160000,{commit},nested")]);
    let id = |path: &str| git_out(&repo, &["rev-parse", &format!(":{path}")]);
    let expected = vec![
        entry("README.md", RevisionEntryKind::File, id("README.md"), 0),
        entry("link", RevisionEntryKind::Link, link, 0),
        entry("nested", RevisionEntryKind::NestedRepository, commit, 0),
        entry("run.sh", RevisionEntryKind::ExecutableFile, id("run.sh"), 0),
        entry("src/deep/sub/leaf.ts", RevisionEntryKind::File, id("src/deep/sub/leaf.ts"), 0),
    ];
    assert_eq!(GitVcs::default().index_entries(&repo.join("src")), Ok(expected));
}

/// Index kinds come from recorded modes even when the working files differ from them.
#[test]
fn index_entries_uses_recorded_modes_when_working_files_differ() {
    let tmp = TempDir::new("index-entry-recorded-modes");
    let repo = init_repo(&tmp.join("repo"));
    git(&repo, &["config", "core.filemode", "false"]);
    git(&repo, &["config", "core.symlinks", "false"]);
    fs::write(repo.join("run.sh"), "echo run\n").unwrap();
    git(&repo, &["add", "run.sh"]);
    git(&repo, &["update-index", "--chmod=+x", "run.sh"]);
    fs::write(repo.join("link"), "target").unwrap();
    let link = git_out(&repo, &["hash-object", "-w", "link"]);
    git(&repo, &["update-index", "--add", "--cacheinfo", &format!("120000,{link},link")]);
    let id = |path: &str| git_out(&repo, &["rev-parse", &format!(":{path}")]);
    let expected = vec![
        entry("README.md", RevisionEntryKind::File, id("README.md"), 0),
        entry("link", RevisionEntryKind::Link, link, 0),
        entry("run.sh", RevisionEntryKind::ExecutableFile, id("run.sh"), 0),
        entry("src/deep/sub/leaf.ts", RevisionEntryKind::File, id("src/deep/sub/leaf.ts"), 0),
    ];
    assert_eq!(GitVcs::default().index_entries(&repo), Ok(expected));
}

#[test]
fn index_entries_lists_all_conflict_stages_beside_merged_paths() {
    let tmp = TempDir::new("index-entry-conflict");
    let repo = init_repo(&tmp.join("repo"));
    fs::write(repo.join("conflict"), "base\n").unwrap();
    let base = commit_all(&repo, "base");
    fs::write(repo.join("conflict"), "ours\n").unwrap();
    let ours = commit_all(&repo, "ours");
    git(&repo, &["checkout", "-q", "--detach", &base]);
    fs::write(repo.join("conflict"), "theirs\n").unwrap();
    let theirs = commit_all(&repo, "theirs");
    // A three-way read-tree needs the index to match its second tree, so `ours` is checked out first.
    git(&repo, &["checkout", "-q", "--detach", &ours]);
    git(&repo, &["read-tree", "-m", &base, &ours, &theirs]);
    let id = |spec: &str| git_out(&repo, &["rev-parse", spec]);
    let expected = vec![
        entry("README.md", RevisionEntryKind::File, id(":README.md"), 0),
        entry("conflict", RevisionEntryKind::File, id(&format!("{base}:conflict")), 1),
        entry("conflict", RevisionEntryKind::File, id(&format!("{ours}:conflict")), 2),
        entry("conflict", RevisionEntryKind::File, id(&format!("{theirs}:conflict")), 3),
        entry("src/deep/sub/leaf.ts", RevisionEntryKind::File, id(":src/deep/sub/leaf.ts"), 0),
    ];
    assert_eq!(GitVcs::default().index_entries(&repo), Ok(expected));
}

#[test]
fn index_entries_expands_sparse_index_outside_the_cone() {
    let tmp = TempDir::new("index-entry-sparse");
    let repo = init_repo(&tmp.join("repo"));
    fs::create_dir_all(repo.join("keep")).unwrap();
    fs::create_dir_all(repo.join("outside/deep")).unwrap();
    fs::write(repo.join("keep/in.txt"), "inside\n").unwrap();
    fs::write(repo.join("outside/deep/out.txt"), "outside\n").unwrap();
    commit_all(&repo, "sparse paths");
    git(&repo, &["sparse-checkout", "init", "--cone", "--sparse-index"]);
    git(&repo, &["sparse-checkout", "set", "--cone", "keep"]);
    let sparse = git_out(&repo, &["ls-files", "--sparse"]);
    assert!(sparse.lines().any(|path| path == "outside/"));
    assert!(sparse.lines().any(|path| path == "src/"));
    let id = |path: &str| git_out(&repo, &["rev-parse", &format!("HEAD:{path}")]);
    let expected = vec![
        entry("README.md", RevisionEntryKind::File, id("README.md"), 0),
        entry("keep/in.txt", RevisionEntryKind::File, id("keep/in.txt"), 0),
        entry("outside/deep/out.txt", RevisionEntryKind::File, id("outside/deep/out.txt"), 0),
        entry("src/deep/sub/leaf.ts", RevisionEntryKind::File, id("src/deep/sub/leaf.ts"), 0),
    ];
    assert_eq!(GitVcs::default().index_entries(&repo.join("keep")), Ok(expected));
}

#[cfg(unix)]
#[test]
fn index_entries_preserves_newlines_in_paths() {
    let tmp = TempDir::new("index-entry-newline");
    let repo = init_repo(&tmp.join("repo"));
    fs::write(repo.join("odd\nname"), "newline\n").unwrap();
    git(&repo, &["add", "odd\nname"]);
    let id = |path: &str| git_out(&repo, &["rev-parse", &format!(":{path}")]);
    let expected = vec![
        entry("README.md", RevisionEntryKind::File, id("README.md"), 0),
        entry("odd\nname", RevisionEntryKind::File, id("odd\nname"), 0),
        entry("src/deep/sub/leaf.ts", RevisionEntryKind::File, id("src/deep/sub/leaf.ts"), 0),
    ];
    assert_eq!(GitVcs::default().index_entries(&repo), Ok(expected));
}
