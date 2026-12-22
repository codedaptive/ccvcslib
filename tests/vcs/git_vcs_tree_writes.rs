// codechi:test zit
//! Object-only tree writes against real git.

use std::fs;
use std::process::Command;
use ccvcslib::{Exclude, Expected, GitVcs, IndexTreeOutcome, MergeOutcome, MoveRefsOutcome, RefMove, ReplayOutcome, Revision, RevisionEntryKind, TreeEntryAt, TreeWithPathsOutcome, TreeWithPathsRefusal, Vcs, VcsError};
use crate::git_fixture::{assert_index_unchanged, commit_all, git_out, stale_file_and_index_snapshot};
use crate::test_repo::{git, init_repo, TempDir};

#[test]
fn tree_of_entries_wuji_record() {
    let tmp = TempDir::new("entries-record");
    let repo = init_repo(&tmp.join("repo"));
    let index = stale_file_and_index_snapshot(&repo);
    let vcs = GitVcs::default();
    let evidence = vcs.write_blob(&repo, b"{\"result\":\"pass\"}\n").unwrap();
    let attachment = vcs.write_blob(&repo, b"\x89PNG\0attachment").unwrap();
    let tree = vcs.tree_of_entries(&repo, &[
        TreeEntryAt { path: "evidence.json".into(), kind: RevisionEntryKind::File, id: evidence.clone() },
        TreeEntryAt { path: "attachments/shot.png".into(), kind: RevisionEntryKind::File, id: attachment.clone() },
    ]).unwrap();
    assert_eq!(git_out(&repo, &["ls-tree", "-r", &tree.0]),
        format!("100644 blob {}\tattachments/shot.png\n100644 blob {}\tevidence.json", attachment.0, evidence.0));
    assert_index_unchanged(&repo, index, "tree_of_entries record");
}

#[test]
fn tree_of_entries_kinds_and_paths() {
    let tmp = TempDir::new("entries-kinds");
    let repo = init_repo(&tmp.join("repo"));
    let index = stale_file_and_index_snapshot(&repo);
    let vcs = GitVcs::default();
    let blob = vcs.write_blob(&repo, b"target text").unwrap();
    let head = Revision(git_out(&repo, &["rev-parse", "HEAD"]));
    for (path, kind, id, mode, object_type) in [
        ("file", RevisionEntryKind::File, &blob, "100644", "blob"),
        ("executable", RevisionEntryKind::ExecutableFile, &blob, "100755", "blob"),
        ("link", RevisionEntryKind::Link, &blob, "120000", "blob"),
        ("nested-repo", RevisionEntryKind::NestedRepository, &head, "160000", "commit"),
        ("-x", RevisionEntryKind::File, &blob, "100644", "blob"),
        ("one/two/leaf", RevisionEntryKind::File, &blob, "100644", "blob"),
    ] {
        let tree = vcs
            .tree_of_entries(&repo, &[TreeEntryAt { path: path.into(), kind, id: id.clone() }])
            .unwrap_or_else(|e| panic!("{path}: {e:?}"));
        assert_eq!(git_out(&repo, &["ls-tree", "-r", &tree.0]), format!("{mode} {object_type} {}\t{path}", id.0), "{path}");
        assert_index_unchanged(&repo, index.clone(), path);
    }
}

#[test]
fn tree_of_entries_empty() {
    let tmp = TempDir::new("entries-empty");
    let repo = init_repo(&tmp.join("repo"));
    let index = stale_file_and_index_snapshot(&repo);
    assert_eq!(GitVcs::default().tree_of_entries(&repo, &[]), Ok(Revision("4b825dc642cb6eb9a060e54bf8d69288fbee4904".into())));
    assert_index_unchanged(&repo, index, "tree_of_entries empty");
}

#[test]
fn tree_of_entries_refuses_unusable_entries() {
    let tmp = TempDir::new("entries-invalid");
    let repo = init_repo(&tmp.join("repo"));
    let vcs = GitVcs::default();
    let blob = vcs.write_blob(&repo, b"valid blob").unwrap();
    let entry = |path: &str| TreeEntryAt { path: path.into(), kind: RevisionEntryKind::File, id: blob.clone() };
    let index = stale_file_and_index_snapshot(&repo);
    for (label, entries) in [
        ("empty", vec![entry("")]),
        ("nul", vec![entry("a\0b")]),
        ("leading slash", vec![entry("/a")]),
        ("trailing slash", vec![entry("a/")]),
        ("empty part", vec![entry("a//b")]),
        ("leading dot", vec![entry("./a")]),
        ("dot part", vec![entry("a/./b")]),
        ("parent part", vec![entry("a/../b")]),
        ("folder kind", vec![TreeEntryAt { kind: RevisionEntryKind::Folder, ..entry("a") }]),
        ("short id", vec![TreeEntryAt { id: Revision("abc".into()), ..entry("a") }]),
        ("nonhex id", vec![TreeEntryAt { id: Revision("g".repeat(40)), ..entry("a") }]),
        ("duplicate", vec![entry("a"), entry("a")]),
        ("parent first", vec![entry("a"), entry("a/b")]),
        ("child first", vec![entry("a/b"), entry("a")]),
    ] {
        let answer = vcs.tree_of_entries(&repo, &entries);
        // An id that is not a full id is section 1 rule 3's bare refusal; every other row is an unusable entry.
        let expected = if label.ends_with(" id") { "not a revision id" } else { "not a usable entry: " };
        assert!(matches!(&answer, Err(VcsError::Failed(failure)) if failure.message.starts_with(expected) && failure.exit_status.is_none()), "{label}: {answer:?}");
        assert_index_unchanged(&repo, index.clone(), label);
    }
}

#[test]
fn tree_of_entries_missing_blob_reports_git_failure() {
    let tmp = TempDir::new("entries-missing");
    let repo = init_repo(&tmp.join("repo"));
    let index = stale_file_and_index_snapshot(&repo);
    let id = "1111111111111111111111111111111111111111";
    let answer = GitVcs::default().tree_of_entries(&repo, &[TreeEntryAt {
        path: "missing".into(), kind: RevisionEntryKind::File, id: Revision(id.into()),
    }]);
    assert!(matches!(&answer, Err(VcsError::Failed(failure)) if failure.exit_status.is_some() && !failure.message.is_empty() && !failure.message.starts_with("not a usable entry: ") && failure.message.contains(id)), "{answer:?}");
    assert_index_unchanged(&repo, index, "tree_of_entries missing blob");
}

fn refs(repo: &std::path::Path) -> String {
    git_out(repo, &["for-each-ref", "--format=%(refname) %(objectname)"])
}

#[test]
fn merge_trees_uses_base_and_attributes_without_touching_checkout() {
    let tmp = TempDir::new("merge-trees");
    let repo = init_repo(&tmp.join("repo"));
    fs::write(repo.join("conflict"), "base\n").unwrap();
    let base = Revision(commit_all(&repo, "base"));
    git(&repo, &["checkout", "-qb", "ours"]);
    fs::write(repo.join("conflict"), "ours\n").unwrap();
    let ours = Revision(commit_all(&repo, "ours"));
    git(&repo, &["checkout", "-qb", "theirs", &base.0]);
    fs::write(repo.join("conflict"), "theirs\n").unwrap();
    let theirs = Revision(commit_all(&repo, "theirs"));
    git(&repo, &["checkout", "-qb", "attributes", &base.0]);
    fs::write(repo.join(".gitattributes"), "conflict merge=union\n").unwrap();
    let attributes = Revision(commit_all(&repo, "attributes"));
    git(&repo, &["checkout", "-q", "ours"]);
    assert!(!repo.join(".gitattributes").exists());
    let before_refs = refs(&repo);
    let head = git_out(&repo, &["rev-parse", "HEAD"]);
    let index = stale_file_and_index_snapshot(&repo);
    let vcs = GitVcs::default();
    let result = vcs.merge_trees(&repo, &ours, &theirs, None, &base).unwrap();
    assert!(matches!(result, MergeOutcome::Conflicted { paths, .. } if paths == vec!["conflict"]));
    let MergeOutcome::Clean { tree } = vcs.merge_trees(&repo, &ours, &theirs, Some(ours.clone()), &base).unwrap() else { panic!("explicit base must make merge clean") };
    assert_eq!(git_out(&repo, &["show", &format!("{}:conflict", tree.0)]), "theirs");
    let MergeOutcome::Clean { tree } = vcs.merge_trees(&repo, &ours, &theirs, None, &attributes).unwrap() else { panic!("union merge must be clean") };
    assert_eq!(git_out(&repo, &["show", &format!("{}:conflict", tree.0)]), "ours\ntheirs");
    assert_eq!(refs(&repo), before_refs);
    assert_eq!(git_out(&repo, &["rev-parse", "HEAD"]), head);
    assert_index_unchanged(&repo, index, "merge_trees");
}

#[test]
fn can_replay_reports_available() {
    let tmp = TempDir::new("can-replay");
    let repo = init_repo(&tmp.join("repo"));
    assert_eq!(GitVcs::default().can_replay(&repo), Ok(true));
}

#[test]
fn replay_onto_proposes_moves_or_reports_conflicts() {
    for conflict in [false, true] {
        let tmp = TempDir::new("replay-onto");
        let repo = init_repo(&tmp.join("repo"));
        fs::write(repo.join("shared"), "base\n").unwrap();
        let base = Revision(commit_all(&repo, "base"));
        git(&repo, &["checkout", "-qb", "topic"]);
        fs::write(repo.join("shared"), "topic\n").unwrap();
        let tip = Revision(commit_all(&repo, "topic"));
        git(&repo, &["checkout", "-qb", "destination", &base.0]);
        fs::write(repo.join(if conflict { "shared" } else { "other" }), "destination\n").unwrap();
        let onto = Revision(commit_all(&repo, "destination"));
        let before_refs = refs(&repo);
        let head = git_out(&repo, &["rev-parse", "HEAD"]);
        let index = stale_file_and_index_snapshot(&repo);
        let vcs = GitVcs::default();
        let outcome = vcs.replay_onto(&repo, &base, "refs/heads/topic", &onto, &base).unwrap();
        assert_eq!(refs(&repo), before_refs, "conflict={conflict}");
        assert_eq!(git_out(&repo, &["rev-parse", "HEAD"]), head);
        assert_index_unchanged(&repo, index, &format!("conflict={conflict}"));
        if conflict {
            assert_eq!(outcome, ReplayOutcome::Conflicted);
        } else {
            let ReplayOutcome::Moves(moves) = outcome else { panic!("expected moves") };
            assert_eq!(moves.len(), 1);
            let new = moves[0].new.clone().unwrap();
            assert_eq!(moves[0], RefMove { name: "refs/heads/topic".into(), expected: Expected::At(tip), new: Some(new.clone()) });
            assert_eq!(git_out(&repo, &["rev-parse", &format!("{}^", new.0)]), onto.0);
            assert_eq!(vcs.move_refs(&repo, &moves, None), Ok(MoveRefsOutcome::Moved));
            assert_eq!(git_out(&repo, &["rev-parse", "refs/heads/topic"]), new.0);
        }
    }
}

#[test]
fn files_as_tree_snapshots_files_and_literal_excludes() {
    let tmp = TempDir::new("files-tree");
    let repo = init_repo(&tmp.join("repo"));
    fs::write(repo.join("deleted"), "delete\n").unwrap();
    let base = Revision(commit_all(&repo, "base"));
    fs::write(repo.join("README.md"), "edited\n").unwrap();
    fs::write(repo.join("new"), "new\n").unwrap();
    #[cfg(not(windows))]
    fs::write(repo.join("a*"), "literal\n").unwrap();
    fs::write(repo.join("ab"), "kept\n").unwrap();
    fs::remove_file(repo.join("deleted")).unwrap();
    let before_refs = refs(&repo);
    let head = git_out(&repo, &["rev-parse", "HEAD"]);
    let index = stale_file_and_index_snapshot(&repo);
    let vcs = GitVcs::default();
    #[cfg(not(windows))]
    let all_names = "README.md\na*\nab\nnew\nsrc/deep/sub/leaf.ts";
    #[cfg(windows)]
    let all_names = "README.md\nab\nnew\nsrc/deep/sub/leaf.ts";
    for (excludes, expected) in [(&[][..], all_names), (&[Exclude::Path("a*".into())][..], "README.md\nab\nnew\nsrc/deep/sub/leaf.ts")] {
        let tree = vcs.files_as_tree(&repo, &base, excludes).unwrap();
        assert_eq!(git_out(&repo, &["ls-tree", "-r", "--name-only", &tree.0]), expected);
        assert_eq!(git_out(&repo, &["show", &format!("{}:README.md", tree.0)]), "edited");
        assert_eq!(git_out(&repo, &["show", &format!("{}:new", tree.0)]), "new");
        assert_index_unchanged(&repo, index.clone(), &format!("{excludes:?}"));
    }
    let objects = git_out(&repo, &["count-objects", "-v"]);
    assert!(matches!(vcs.files_as_tree(&repo.join("src"), &base, &[]), Err(VcsError::Failed(_))));
    assert_eq!(git_out(&repo, &["count-objects", "-v"]), objects);
    assert_eq!(refs(&repo), before_refs);
    assert_eq!(git_out(&repo, &["rev-parse", "HEAD"]), head);
    assert_index_unchanged(&repo, index, "after the failed call from src");
}

#[test]
fn files_as_tree_excludes_folders_and_exact_paths_while_adding() {
    let tmp = TempDir::new("files-tree-excludes");
    let repo = init_repo(&tmp.join("repo"));
    for path in ["node_modules/x", "a/target/y", "d/f1", "d/f2", "-out/x", "a/-out/y", "-big.bin", "b/-big.bin"] {
        fs::create_dir_all(repo.join(path).parent().unwrap()).unwrap();
        fs::write(repo.join(path), format!("base {path}")).unwrap();
    }
    let base = Revision(commit_all(&repo, "base"));
    for path in ["node_modules/x", "a/target/y", "b/target/z", "nested/build/out/z", "tx/z", "target", "fa", "new-file", "-out/x", "a/-out/y", "-big.bin", "b/-big.bin", "x/y"] {
        fs::create_dir_all(repo.join(path).parent().unwrap()).unwrap();
        fs::write(repo.join(path), format!("working {path}")).unwrap();
    }
    #[cfg(not(windows))]
    for path in ["t*/z", "f?"] {
        fs::create_dir_all(repo.join(path).parent().unwrap()).unwrap();
        fs::write(repo.join(path), format!("working {path}")).unwrap();
    }
    fs::remove_dir_all(repo.join("d")).unwrap();
    fs::write(repo.join("d"), "replacing folder").unwrap();
    let index = stale_file_and_index_snapshot(&repo);
    let vcs = GitVcs::default();
    type Case = (Vec<Exclude>, Vec<(&'static str, bool)>, bool, Vec<(&'static str, &'static str)>);
    let cases: [Case; 9] = [
        (vec![Exclude::Folder("node_modules".into()), Exclude::Folder("target".into())],
            vec![("node_modules/x", true), ("a/target/y", true), ("b/target/z", false), ("target", true)], true, vec![]),
        (vec![Exclude::Path("new-file".into())], vec![("new-file", false)], false, vec![]),
        (vec![Exclude::Path("d".into())], vec![("d", false), ("d/f1", false), ("d/f2", false)], false, vec![]),
        (vec![Exclude::Folder("build/out".into())], vec![("nested/build/out/z", false)], false, vec![]),
        (vec![Exclude::Folder("t*".into())], vec![#[cfg(not(windows))] ("t*/z", false), ("tx/z", true)], false, vec![]),
        (vec![Exclude::Path("f?".into())], vec![#[cfg(not(windows))] ("f?", false), ("fa", true)], false, vec![]),
        (vec![Exclude::Folder("-out".into())], vec![("-out/x", true), ("a/-out/y", true)], false,
            vec![("-out/x", "base -out/x"), ("a/-out/y", "base a/-out/y")]),
        (vec![Exclude::Path("-big.bin".into())], vec![("-big.bin", true), ("b/-big.bin", true)], false,
            vec![("-big.bin", "base -big.bin"), ("b/-big.bin", "working b/-big.bin")]),
        (vec![Exclude::Path("x".into())], vec![("x/y", true)], false, vec![]),
    ];
    for (excludes, checks, preserve_base, contents) in cases {
        let answer = vcs.files_as_tree(&repo, &base, excludes.as_slice());
        assert!(answer.is_ok(), "{excludes:?}: {answer:?}");
        let tree = answer.unwrap();
        let names = git_out(&repo, &["ls-tree", "-r", "--name-only", &tree.0]);
        for (path, present) in checks {
            assert_eq!(names.lines().any(|name| name == path), present, "{excludes:?}: {path}");
        }
        for (path, expected) in contents {
            assert_eq!(git_out(&repo, &["show", &format!("{}:{path}", tree.0)]), expected, "{excludes:?}: {path}");
        }
        if preserve_base {
            for path in ["node_modules/x", "a/target/y"] {
                assert_eq!(git_out(&repo, &["rev-parse", &format!("{}:{path}", tree.0)]),
                    git_out(&repo, &["rev-parse", &format!("{}:{path}", base.0)]), "{path}");
            }
        }
        assert_index_unchanged(&repo, index.clone(), &format!("{excludes:?}"));
    }
}

#[test]
fn files_as_tree_excludes_literal_metacharacters() {
    for (literal, near) in [
        ("a*b", "axb"), ("f?", "fa"), ("b[1]", "b1"), ("big]", "big"), ("!x", "x"), ("x", "y"),
        #[cfg(unix)]
        ("w\\z", "wz"),
    ] {
        for folder in [false, true] {
            let tmp = TempDir::new("files-tree-literal");
            let repo = init_repo(&tmp.join("repo"));
            let base = Revision(git_out(&repo, &["rev-parse", "HEAD"]));
            let path = |name: &str| if folder { format!("{name}/f") } else { name.to_owned() };
            for name in [near, literal] {
                if cfg!(windows) && name.contains(['*', '?']) { continue; }
                let file = repo.join(path(name));
                fs::create_dir_all(file.parent().unwrap()).unwrap();
                fs::write(file, "new").unwrap();
                if folder && name == literal {
                    let nested = repo.join("c").join(path(name));
                    fs::create_dir_all(nested.parent().unwrap()).unwrap();
                    fs::write(nested, "new").unwrap();
                }
            }
            let exclude = if folder { Exclude::Folder(literal.into()) } else { Exclude::Path(literal.into()) };
            let tree = GitVcs::default()
                .files_as_tree(&repo, &base, &[exclude])
                .unwrap_or_else(|e| panic!("{literal:?} folder={folder}: {e:?}"));
            let names = git_out(&repo, &["ls-tree", "-rz", "--name-only", &tree.0]);
            assert!(names.split('\0').any(|name| name == path(near)), "{literal:?} folder={folder}: near miss");
            if !cfg!(windows) || !literal.contains(['*', '?']) {
                assert!(!names.split('\0').any(|name| name == path(literal)), "{literal:?} folder={folder}: excluded path");
                if folder {
                    assert!(!names.split('\0').any(|name| name == format!("c/{}", path(literal))), "{literal:?} folder={folder}: nested folder");
                }
            }
        }
    }
}

#[cfg(windows)]
#[test]
fn files_as_tree_refuses_backslash_excludes_before_writing() {
    let tmp = TempDir::new("files-tree-backslash");
    let repo = init_repo(&tmp.join("repo"));
    let base = Revision(git_out(&repo, &["rev-parse", "HEAD"]));
    fs::write(repo.join("new"), "unwritten object").unwrap();
    let objects = git_out(&repo, &["count-objects", "-v"]);
    for exclude in [Exclude::Folder("w\\z".into()), Exclude::Path("w\\z".into())] {
        let answer = GitVcs::default().files_as_tree(&repo, &base, std::slice::from_ref(&exclude));
        assert!(matches!(&answer, Err(VcsError::Failed(failure)) if failure.message.starts_with("not a usable exclude: ")), "{exclude:?}: {answer:?}");
        assert_eq!(git_out(&repo, &["count-objects", "-v"]), objects, "{exclude:?}: objects written");
    }
}

#[test]
fn files_as_tree_preserves_paths_outside_sparse_cone() {
    let tmp = TempDir::new("files-tree-sparse");
    let repo = init_repo(&tmp.join("repo"));
    fs::create_dir_all(repo.join("outside")).unwrap();
    fs::write(repo.join("outside/file"), "outside base\n").unwrap();
    let base = Revision(commit_all(&repo, "base"));
    git(&repo, &["sparse-checkout", "set", "--cone", "src"]);
    assert!(!repo.join("outside/file").exists());
    fs::write(repo.join("src/deep/sub/leaf.ts"), "changed\n").unwrap();
    let index = stale_file_and_index_snapshot(&repo);
    let before_refs = refs(&repo);
    let tree = GitVcs::default().files_as_tree(&repo, &base, &[]).unwrap();
    assert_eq!(git_out(&repo, &["show", &format!("{}:outside/file", tree.0)]), "outside base");
    assert_eq!(git_out(&repo, &["show", &format!("{}:src/deep/sub/leaf.ts", tree.0)]), "changed");
    assert_eq!(refs(&repo), before_refs);
    assert_index_unchanged(&repo, index, "files_as_tree in a sparse cone");
}

#[test]
fn files_as_tree_takes_files_outside_sparse_cone() {
    let tmp = TempDir::new("files-tree-cone");
    let repo = init_repo(&tmp.join("repo"));
    fs::create_dir_all(repo.join("outside")).unwrap();
    fs::write(repo.join("outside/kept"), "outside base\n").unwrap();
    fs::write(repo.join("outside/over"), "over base\n").unwrap();
    commit_all(&repo, "cone base");
    git(&repo, &["checkout", "-q", "-b", "ahead"]);
    fs::create_dir_all(repo.join("far")).unwrap();
    fs::write(repo.join("far/ahead"), "only in base\n").unwrap();
    let base = Revision(commit_all(&repo, "ahead"));
    git(&repo, &["checkout", "-q", "-"]);
    git(&repo, &["sparse-checkout", "set", "--cone", "src"]);
    assert!(!repo.join("outside/kept").exists() && !repo.join("far").exists(), "outside the cone is not on disk");
    fs::create_dir_all(repo.join("outside")).unwrap();
    fs::write(repo.join("outside/new"), "new outside\n").unwrap();
    fs::write(repo.join("outside/over"), "written outside\n").unwrap();
    fs::remove_file(repo.join("src/deep/sub/leaf.ts")).unwrap();
    let answer = GitVcs::default().files_as_tree(&repo, &base, &[]);
    let Ok(tree) = answer else { panic!("files_as_tree in a cone copy: {answer:?}") };
    let names = git_out(&repo, &["ls-tree", "-r", "--name-only", &tree.0]);
    let rows = [
        ("outside/kept", Some("outside base")),
        ("far/ahead", Some("only in base")),
        ("outside/new", Some("new outside")),
        ("outside/over", Some("over base")),
        ("README.md", Some("# fixture")),
        ("src/deep/sub/leaf.ts", None),
    ];
    for (path, expected) in rows {
        let found = names.lines().any(|name| name == path)
            .then(|| git_out(&repo, &["show", &format!("{}:{path}", tree.0)]));
        assert_eq!(found.as_deref(), expected, "{path}");
    }
}

#[test]
fn files_as_tree_keeps_base_file_over_new_file_below_it_outside_cone() {
    let tmp = TempDir::new("files-tree-cone-file-parent");
    let repo = init_repo(&tmp.join("repo"));
    fs::create_dir_all(repo.join("outside")).unwrap();
    fs::write(repo.join("outside/over"), "over base\n").unwrap();
    let base = Revision(commit_all(&repo, "cone base"));
    git(&repo, &["sparse-checkout", "set", "--cone", "src"]);
    assert!(!repo.join("outside/over").exists());
    fs::create_dir_all(repo.join("outside/over")).unwrap();
    fs::write(repo.join("outside/over/x"), "below base file\n").unwrap();
    let answer = GitVcs::default().files_as_tree(&repo, &base, &[]);
    let Ok(tree) = answer else { panic!("files_as_tree in a cone copy: {answer:?}") };
    let names = git_out(&repo, &["ls-tree", "-r", "--name-only", &tree.0]);
    let rows = [("outside/over", Some("over base")), ("outside/over/x", None)];
    for (path, expected) in rows {
        let found = names.lines().any(|name| name == path)
            .then(|| git_out(&repo, &["show", &format!("{}:{path}", tree.0)]));
        assert_eq!(found.as_deref(), expected, "{path}");
    }
}

/// Question 57 in a copy that says it is partial (`core.sparseCheckout=true`) but has no sparse-checkout file: Failed
/// with git's exit status, and no ref or the copy's own index moved.
#[test]
fn files_as_tree_fails_in_sparse_copy_without_pattern_file() {
    let tmp = TempDir::new("files-tree-no-patterns");
    let repo = init_repo(&tmp.join("repo"));
    let base = Revision(git_out(&repo, &["rev-parse", "HEAD"]));
    git(&repo, &["config", "core.sparseCheckout", "true"]);
    assert!(!repo.join(".git/info/sparse-checkout").exists());
    let index = stale_file_and_index_snapshot(&repo);
    let before_refs = refs(&repo);
    let answer = GitVcs::default().files_as_tree(&repo, &base, &[]);
    assert!(matches!(&answer, Err(VcsError::Failed(failure)) if failure.exit_status.is_some()), "{answer:?}");
    assert_eq!(refs(&repo), before_refs);
    assert_index_unchanged(&repo, index, "files_as_tree without a pattern file");
}

#[test]
fn index_as_tree_reads_staged_not_working_copy_from_any_folder() {
    let tmp = TempDir::new("index-tree");
    let repo = init_repo(&tmp.join("repo"));
    fs::write(repo.join("README.md"), "staged\n").unwrap();
    git(&repo, &["add", "README.md"]);
    fs::write(repo.join("README.md"), "unstaged\n").unwrap();
    let before_refs = refs(&repo);
    let index = stale_file_and_index_snapshot(&repo);
    let vcs = GitVcs::default();
    let mut trees = Vec::new();
    for dir in [&repo, &repo.join("src/deep")] {
        let IndexTreeOutcome::Tree(tree) = vcs.index_as_tree(dir).unwrap() else { panic!("expected tree") };
        assert_eq!(git_out(&repo, &["show", &format!("{}:README.md", tree.0)]), "staged");
        trees.push(tree);
    }
    assert_eq!(refs(&repo), before_refs);
    assert_index_unchanged(&repo, index, "index_as_tree from top and subfolder");
    let plain_tree = git_out(&repo, &["write-tree"]);
    for tree in trees { assert_eq!(tree.0, plain_tree); }
}

#[test]
fn no_refresh_index_as_tree_split_index() {
    let tmp = TempDir::new("index-tree-split");
    let repo = init_repo(&tmp.join("repo"));
    git(&repo, &["config", "core.splitIndex", "true"]);
    git(&repo, &["update-index", "--split-index"]);
    fs::write(repo.join("README.md"), "staged split\n").unwrap();
    git(&repo, &["add", "README.md"]);
    let copy = tmp.join("index-copy");
    fs::copy(repo.join(".git/index"), &copy).unwrap();
    let expected = Command::new("git").args(["write-tree"]).current_dir(&repo)
        .env("GIT_INDEX_FILE", &copy).output().unwrap();
    assert!(expected.status.success());
    let shared = || {
        let mut names: Vec<_> = fs::read_dir(repo.join(".git")).unwrap()
            .map(|entry| entry.unwrap().file_name())
            .filter(|name| name.to_string_lossy().starts_with("sharedindex."))
            .collect();
        names.sort();
        names
    };
    let before_shared = shared();
    let before_index = fs::read(repo.join(".git/index")).unwrap();
    let IndexTreeOutcome::Tree(tree) = GitVcs::default().index_as_tree(&repo).unwrap() else { panic!("expected tree") };
    let after_shared = shared();
    assert_eq!(tree.0, String::from_utf8(expected.stdout).unwrap().trim());
    assert_eq!(after_shared, before_shared);
    assert_eq!(fs::read(repo.join(".git/index")).unwrap(), before_index);
}

#[test]
fn no_refresh_files_as_tree_split_index_writes_no_shared_base() {
    let tmp = TempDir::new("files-tree-split");
    let repo = init_repo(&tmp.join("repo"));
    let head = Revision(git_out(&repo, &["rev-parse", "HEAD"]));
    git(&repo, &["config", "core.splitIndex", "true"]);
    git(&repo, &["config", "splitIndex.maxPercentChange", "0"]);
    git(&repo, &["update-index", "--split-index"]);
    fs::write(repo.join("README.md"), "changed split\n").unwrap();
    fs::write(repo.join("new"), "untracked split\n").unwrap();
    let shared = || {
        let mut names: Vec<_> = fs::read_dir(repo.join(".git")).unwrap()
            .map(|entry| entry.unwrap().file_name())
            .filter(|name| name.to_string_lossy().starts_with("sharedindex."))
            .collect();
        names.sort();
        names
    };
    let before_shared = shared();
    let before_index = fs::read(repo.join(".git/index")).unwrap();
    let tree = GitVcs::default().files_as_tree(&repo, &head, &[]).unwrap();
    assert_eq!(git_out(&repo, &["ls-tree", "-r", "--name-only", &tree.0]), "README.md\nnew\nsrc/deep/sub/leaf.ts");
    assert_eq!(git_out(&repo, &["show", &format!("{}:README.md", tree.0)]), "changed split");
    assert_eq!(git_out(&repo, &["show", &format!("{}:new", tree.0)]), "untracked split");
    assert_eq!(shared(), before_shared);
    assert_eq!(fs::read(repo.join(".git/index")).unwrap(), before_index);
}

#[test]
fn index_as_tree_reports_unmerged_paths_from_top() {
    let tmp = TempDir::new("index-tree-conflict");
    let repo = init_repo(&tmp.join("repo"));
    fs::write(repo.join("src/deep/conflict"), "base\n").unwrap();
    let base = commit_all(&repo, "base");
    git(&repo, &["checkout", "-qb", "side"]);
    fs::write(repo.join("src/deep/conflict"), "side\n").unwrap();
    commit_all(&repo, "side");
    git(&repo, &["checkout", "-qb", "other", &base]);
    fs::write(repo.join("src/deep/conflict"), "other\n").unwrap();
    commit_all(&repo, "other");
    let status = Command::new("git").args(["merge", "side"]).current_dir(&repo).output().unwrap().status;
    assert!(!status.success());
    assert_ne!(git_out(&repo, &["ls-files", "-u", "--", "src/deep/conflict"]), "", "merge left no conflict");
    let index = stale_file_and_index_snapshot(&repo);
    for dir in [&repo, &repo.join("src")] {
        assert_eq!(GitVcs::default().index_as_tree(dir), Ok(IndexTreeOutcome::Unmerged(vec!["src/deep/conflict".into()])));
    }
    assert_index_unchanged(&repo, index, "index_as_tree with unmerged paths");
}

#[test]
fn index_as_tree_with_missing_index_is_empty() {
    let tmp = TempDir::new("index-tree-missing");
    let repo = init_repo(&tmp.join("repo"));
    fs::remove_file(repo.join(".git/index")).unwrap();
    assert_eq!(GitVcs::default().index_as_tree(&repo), Ok(IndexTreeOutcome::Tree(Revision("4b825dc642cb6eb9a060e54bf8d69288fbee4904".into()))));
    assert!(!repo.join(".git/index").exists());
}

#[test]
fn tree_with_paths_adds_and_removes_a_leading_dash_path() {
    let tmp = TempDir::new("tree-dash-path");
    let repo = init_repo(&tmp.join("repo"));
    let without = Revision(git_out(&repo, &["rev-parse", "HEAD"]));
    fs::write(repo.join("-x"), "dash contents\n").unwrap();
    let with = Revision(commit_all(&repo, "with dash path"));
    for (label, base, from, expected) in [
        ("add", &without, &with, "-x"),
        ("remove", &with, &without, ""),
    ] {
        let answer = GitVcs::default().tree_with_paths(&repo, base, from, &["-x".into()]);
        let Ok(TreeWithPathsOutcome::Tree(tree)) = answer else { panic!("{label}: {answer:?}") };
        assert_eq!(git_out(&repo, &["ls-tree", "-r", "--name-only", &tree.0, "--", "-x"]), expected, "{label}");
        if label == "add" {
            assert_eq!(git_out(&repo, &["show", &format!("{}:-x", tree.0)]), "dash contents", "{label}: contents");
        }
    }
}

#[test]
fn tree_with_paths_selects_literal_entries_and_refuses_invalid_paths() {
    let tmp = TempDir::new("tree-paths");
    let repo = init_repo(&tmp.join("repo"));
    for (path, contents) in [("changed", "old"), ("removed", "remove"), ("keep", "keep"), ("base-dir/file", "base folder")] {
        if let Some(parent) = repo.join(path).parent() { fs::create_dir_all(parent).unwrap(); }
        fs::write(repo.join(path), contents).unwrap();
    }
    let base = Revision(commit_all(&repo, "base"));
    fs::write(repo.join("changed"), "new").unwrap();
    fs::write(repo.join("added"), "added").unwrap();
    // Windows cannot hold a file name with `*` or `:`, so there the `a*` and `a:b` rows are left out (spec section 13).
    let odd: &[(&str, &str)] = if cfg!(windows) { &[] } else { &[("a*", "star"), ("a:b", "colon")] };
    for (path, contents) in odd {
        fs::write(repo.join(path), contents).unwrap();
    }
    fs::remove_file(repo.join("removed")).unwrap();
    fs::remove_dir_all(repo.join("base-dir")).unwrap();
    fs::create_dir_all(repo.join("from-dir")).unwrap();
    fs::write(repo.join("from-dir/file"), "from folder").unwrap();
    let from = Revision(commit_all(&repo, "from"));
    let index = stale_file_and_index_snapshot(&repo);
    let before_refs = refs(&repo);
    let vcs = GitVcs::default();
    let paths: Vec<String> = ["changed", "added", "removed"].into_iter().chain(odd.iter().map(|(path, _)| *path)).map(String::from).collect();
    let TreeWithPathsOutcome::Tree(tree) = vcs.tree_with_paths(&repo, &base, &from, &paths).unwrap() else { panic!("expected tree") };
    let listed = if cfg!(windows) {
        "README.md\nadded\nbase-dir/file\nchanged\nkeep\nsrc/deep/sub/leaf.ts"
    } else {
        "README.md\na*\na:b\nadded\nbase-dir/file\nchanged\nkeep\nsrc/deep/sub/leaf.ts"
    };
    assert_eq!(git_out(&repo, &["ls-tree", "-r", "--name-only", &tree.0]), listed);
    for (path, contents) in [("changed", "new"), ("added", "added"), ("keep", "keep")].iter().chain(odd) {
        assert_eq!(git_out(&repo, &["show", &format!("{}:{path}", tree.0)]), *contents);
    }
    assert_eq!(vcs.tree_with_paths(&repo, &base, &from, &[]), Ok(TreeWithPathsOutcome::Tree(Revision(git_out(&repo, &["rev-parse", &format!("{}^{{tree}}", base.0)])))));
    for (paths, refusal) in [
        (vec!["".into()], TreeWithPathsRefusal::Unusable { path: "".into() }),
        (vec!["a/".into()], TreeWithPathsRefusal::NotAsStored { path: "a/".into() }),
        (vec!["a".into(), "a/b".into()], TreeWithPathsRefusal::Overlap { folder: "a".into(), inner: "a/b".into() }),
        (vec!["from-dir".into()], TreeWithPathsRefusal::FolderInFrom { path: "from-dir".into() }),
        (vec!["base-dir".into()], TreeWithPathsRefusal::FolderInBase { path: "base-dir".into() }),
    ] {
        assert_eq!(vcs.tree_with_paths(&repo, &base, &from, &paths), Ok(TreeWithPathsOutcome::Refused(refusal)), "{paths:?}");
    }
    assert_eq!(refs(&repo), before_refs);
    assert_index_unchanged(&repo, index, "tree_with_paths");
}
