// codechi:test zut
//! Commit and history questions against real git objects, including merge topology and patch identity.

use std::io::Write;
use std::path::Path;
use std::process::{Command, Stdio};

use ccvcslib::{GitVcs, Person, Revision, SeriesRange, Vcs, VcsError};
use crate::git_fixture::git_out;
use crate::test_repo::{git, init_repo, TempDir};

fn run_git(repo: &Path, args: &[&str], input: &[u8], env: &[(&str, &str)]) -> Vec<u8> {
    let mut command = Command::new("git");
    command.args(["-c", "commit.gpgsign=false"]).args(args).current_dir(repo)
        .env_remove("GIT_DIR").env_remove("GIT_WORK_TREE").env_remove("GIT_INDEX_FILE")
        .stdin(Stdio::piped()).stdout(Stdio::piped()).stderr(Stdio::piped());
    for (key, value) in env { command.env(key, value); }
    let mut child = command.spawn().unwrap();
    child.stdin.take().unwrap().write_all(input).unwrap();
    let out = child.wait_with_output().unwrap();
    assert!(out.status.success(), "git {args:?}: {}", String::from_utf8_lossy(&out.stderr));
    out.stdout
}

fn output_id(bytes: Vec<u8>) -> Revision {
    Revision(String::from_utf8(bytes).unwrap().trim().to_owned())
}

fn tree(repo: &Path, files: &[(&str, &str)]) -> Revision {
    let mut entries = Vec::new();
    for (name, content) in files {
        let blob = output_id(run_git(repo, &["hash-object", "-w", "--stdin"], content.as_bytes(), &[]));
        entries.extend_from_slice(format!("100644 blob {}\t{}\0", blob.0, name).as_bytes());
    }
    output_id(run_git(repo, &["mktree", "-z"], &entries, &[]))
}

fn commit(repo: &Path, tree: &Revision, parents: &[&Revision], message: &[u8], variant: bool) -> Revision {
    let mut args = vec!["commit-tree", tree.0.as_str()];
    for parent in parents { args.extend(["-p", parent.0.as_str()]); }
    let (author, email, date) = if variant {
        ("Second Author", "second@example.invalid", "1334567890 -0700")
    } else {
        ("First Author", "first@example.invalid", "1234567890 +0130")
    };
    output_id(run_git(repo, &args, message, &[
        ("GIT_AUTHOR_NAME", author), ("GIT_AUTHOR_EMAIL", email), ("GIT_AUTHOR_DATE", date),
        ("GIT_COMMITTER_NAME", "Committer"), ("GIT_COMMITTER_EMAIL", "committer@example.invalid"),
        ("GIT_COMMITTER_DATE", "1234567990 -0230"),
    ]))
}

fn patch_id(repo: &Path, id: &Revision) -> Option<String> {
    let patch = run_git(repo, &[
        "-c", "core.quotePath=true", "-c", "core.attributesFile=/dev/null",
        "-c", "diff.suppressBlankEmpty=false", "-c", "core.bigFileThreshold=512m",
        "diff-tree", "-p", "--root", "--diff-merges=first-parent", "--no-color", "--no-ext-diff",
        "--no-textconv", "--no-renames", "--no-relative", "--src-prefix=a/", "--dst-prefix=b/",
        "--diff-algorithm=myers", "--indent-heuristic", "--unified=3", "--ignore-submodules=none",
        "--submodule=short", "--full-index", &id.0,
    ], b"", &[("GIT_DIFF_OPTS", ""), ("GIT_CONFIG_COUNT", "0"), ("GIT_ATTR_NOSYSTEM", "1"), ("GIT_ATTR_SOURCE", &id.0)]);
    let output = run_git(repo, &["patch-id", "--stable"], &patch, &[("GIT_CONFIG_COUNT", "0")]);
    String::from_utf8(output).unwrap().split_whitespace().next().map(str::to_owned)
}

fn unknown() -> Revision { Revision("0000000000000000000000000000000000000000".into()) }

struct History {
    root: Revision,
    main: Revision,
    side: Revision,
    merge: Revision,
    other: Revision,
    second_parent_base: Revision,
}

fn history(repo: &Path) -> History {
    let t = tree(repo, &[("file", "content\n")]);
    let root = commit(repo, &t, &[], b"root\n", false);
    let main = commit(repo, &t, &[&root], b"main\n", false);
    let side = commit(repo, &t, &[&root], b"side\n", false);
    let merge = commit(repo, &t, &[&main, &side], b"merge\n\nsecond line\n", false);
    let other = commit(repo, &t, &[], b"unrelated\n", true);
    let second_parent_base = commit(repo, &t, &[&other, &main], b"second-parent base\n", false);
    History { root, main, side, merge, other, second_parent_base }
}

#[test]
fn commit_details() {
    let tmp = TempDir::new("commit-details");
    let repo = init_repo(&tmp.join("repo"));
    let h = history(&repo);
    std::fs::write(repo.join(".mailmap"), "Mapped <mapped@example.invalid> First Author <first@example.invalid>\n").unwrap();
    let author = Person { name: "First Author".into(), email: "first@example.invalid".into(), date: "1234567890 +0130".into() };
    let committer = Person { name: "Committer".into(), email: "committer@example.invalid".into(), date: "1234567990 -0230".into() };
    let uppercase = Revision(h.merge.0.to_ascii_uppercase());
    for (label, id, parents, message) in [
        ("root", &h.root, vec![], "root\n"),
        ("merge", &h.merge, vec![h.main.clone(), h.side.clone()], "merge\n\nsecond line\n"),
        ("uppercase merge id", &uppercase, vec![h.main.clone(), h.side.clone()], "merge\n\nsecond line\n"),
    ] {
        let details = GitVcs::default().commit_details(&repo, id).unwrap();
        assert_eq!(details.tree.0, git_out(&repo, &["rev-parse", &format!("{}^{{tree}}", id.0.to_ascii_lowercase())]), "{label}");
        assert_eq!(details.parents, parents, "{label}");
        assert_eq!(details.author, author, "{label}");
        assert_eq!(details.committer, committer, "{label}");
        assert_eq!(details.message, message, "{label}");
        let mut args = vec!["commit-tree", details.tree.0.as_str()];
        for parent in &details.parents { args.extend(["-p", parent.0.as_str()]); }
        let rebuilt = output_id(run_git(&repo, &args, details.message.as_bytes(), &[
            ("GIT_AUTHOR_NAME", &details.author.name), ("GIT_AUTHOR_EMAIL", &details.author.email),
            ("GIT_AUTHOR_DATE", &details.author.date), ("GIT_COMMITTER_NAME", &details.committer.name),
            ("GIT_COMMITTER_EMAIL", &details.committer.email), ("GIT_COMMITTER_DATE", &details.committer.date),
        ]));
        assert_eq!(rebuilt.0, id.0.to_ascii_lowercase(), "{label}: round trip");
    }
    git(&repo, &["tag", "-a", "-m", "annotated", "annotated", &h.root.0]);
    for (label, id) in [
        ("unknown", unknown()),
        ("tree", Revision(git_out(&repo, &["rev-parse", &format!("{}^{{tree}}", h.root.0)]))),
        ("annotated tag", Revision(git_out(&repo, &["rev-parse", "refs/tags/annotated"]))),
    ] {
        assert!(matches!(GitVcs::default().commit_details(&repo, &id), Err(VcsError::Failed(_))), "{label}");
    }
}

#[test]
fn commit_details_answers_every_commit_git_reads() {
    let tmp = TempDir::new("commit-details-lenient");
    let repo = init_repo(&tmp.join("repo"));
    let t = tree(&repo, &[("file", "content\n")]);
    let parent = commit(&repo, &t, &[], b"parent\n", false);
    let author = b"author A <a@x> 1 +0000\n".as_slice();
    let committer = b"committer C <c@x> 1 +0000\n".as_slice();
    type Identity<'a> = (&'a str, &'a str, &'a str);
    type Expected<'a> = Result<(Identity<'a>, Identity<'a>, &'a str), &'a str>;
    type Row<'a> = (&'a str, &'a [u8], &'a [u8], &'a [u8], &'a [u8], Expected<'a>);
    let rows: &[Row<'_>] = &[
        ("author without date", b"author A <a@x>\n", committer, b"", b"m\n", Ok((("A", "a@x", ""), ("C", "c@x", "1 +0000"), "m\n"))),
        ("committer without space before <", author, b"committer C<c@x> 1 +0000\n", b"", b"m\n", Ok((("A", "a@x", "1 +0000"), ("C", "c@x", "1 +0000"), "m\n"))),
        ("author without space after > and extra date text", b"author A <a@x>1 +0000 junk\n", committer, b"", b"m\n", Ok((("A", "a@x", "1 +0000"), ("C", "c@x", "1 +0000"), "m\n"))),
        ("author without email", b"author A 1 +0000\n", committer, b"", b"m\n", Ok((("", "", ""), ("C", "c@x", "1 +0000"), "m\n"))),
        ("empty author name and email", b"author  <> 0 +0000\n", committer, b"", b"m\n", Ok((("", "", "0 +0000"), ("C", "c@x", "1 +0000"), "m\n"))),
        ("committer with nested angle bracket", author, b"committer Odd <Name <x> 1 -0100\n", b"", b"m\n", Ok((("A", "a@x", "1 +0000"), ("Odd", "Name <x", "1 -0100"), "m\n"))),
        ("Latin-1 name and message", b"author Jos\xe9 <a@x> 1 +0000\n", committer, b"encoding ISO-8859-1\n", b"caf\xe9\n", Ok((("José", "a@x", "1 +0000"), ("C", "c@x", "1 +0000"), "café\n"))),
        ("unknown encoding with UTF-8", author, committer, b"encoding x-nonsense\n", "café\n".as_bytes(), Ok((("A", "a@x", "1 +0000"), ("C", "c@x", "1 +0000"), "café\n"))),
        ("unknown encoding with non-UTF-8", author, committer, b"encoding x-nonsense\n", b"caf\xe9\n", Err("commit message is not UTF-8")),
        ("stored leading newline and trailing spaces", author, committer, b"", b"\nlead  \n", Ok((("A", "a@x", "1 +0000"), ("C", "c@x", "1 +0000"), "\nlead  \n"))),
        ("stored NUL", author, committer, b"", b"a\0b\n", Ok((("A", "a@x", "1 +0000"), ("C", "c@x", "1 +0000"), "a\0b\n"))),
        ("UTF-8 header stored NUL", author, committer, b"encoding UTF-8\n", b"a\0b\n", Ok((("A", "a@x", "1 +0000"), ("C", "c@x", "1 +0000"), "a\0b\n"))),
        ("utf8 stored NUL", author, committer, b"encoding utf8\n", b"a\0b\n", Ok((("A", "a@x", "1 +0000"), ("C", "c@x", "1 +0000"), "a\0b\n"))),
        ("ISO-8859-1 stored NUL", author, committer, b"encoding ISO-8859-1\n", b"lead\0tail\n", Err("commit message holds a NUL byte")),
    ];
    let mut failures = Vec::new();
    for &(label, author_line, committer_line, encoding, message, expected) in rows {
        let object = [format!("tree {}\nparent {}\n", t.0, parent.0).as_bytes(), author_line, committer_line, encoding, b"\n", message].concat();
        let id = output_id(run_git(&repo, &["hash-object", "-t", "commit", "--literally", "-w", "--stdin"], &object, &[]));
        let actual = GitVcs::default().commit_details(&repo, &id);
        match (actual, expected) {
            (Ok(details), Ok((a, c, message))) => {
                let actual = (details.tree, details.parents, details.author, details.committer, details.message);
                let expected = (t.clone(), vec![parent.clone()],
                    Person { name: a.0.into(), email: a.1.into(), date: a.2.into() },
                    Person { name: c.0.into(), email: c.1.into(), date: c.2.into() }, message.into());
                if actual != expected { failures.push(format!("{label}: got {actual:?}, expected {expected:?}")); }
            }
            (Err(VcsError::Failed(failure)), Err(expected)) => {
                if failure.message != expected { failures.push(format!("{label}: got {:?}, expected {expected:?}", failure.message)); }
            }
            (actual, expected) => failures.push(format!("{label}: got {actual:?}, expected {expected:?}")),
        }
    }
    for (label, encoding) in [
        ("headers-only no encoding", ""),
        ("headers-only with encoding UTF-8", "encoding UTF-8\n"),
        ("headers-only with encoding ISO-8859-1", "encoding ISO-8859-1\n"),
    ] {
        let object = format!("tree {}\nparent {}\nauthor A <a@x> 1 +0000\ncommitter C <c@x> 1 +0000\n{encoding}", t.0, parent.0);
        let id = output_id(run_git(&repo, &["hash-object", "-t", "commit", "--literally", "-w", "--stdin"], object.as_bytes(), &[]));
        let actual = GitVcs::default().commit_details(&repo, &id)
            .map(|d| (d.tree, d.parents, d.author, d.committer, d.message));
        let expected = Ok((t.clone(), vec![parent.clone()],
            Person { name: "A".into(), email: "a@x".into(), date: "1 +0000".into() },
            Person { name: "C".into(), email: "c@x".into(), date: "1 +0000".into() }, String::new()));
        if actual != expected { failures.push(format!("{label}: got {actual:?}, expected {expected:?}")); }
    }
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}

#[test]
fn commits_between() {
    let tmp = TempDir::new("commits-between");
    let repo = init_repo(&tmp.join("repo"));
    let h = history(&repo);
    for (label, base, tip, expected) in [
        ("merge topology", &h.root, &h.merge, None),
        ("same", &h.merge, &h.merge, Some(vec![])),
        ("base holds tip", &h.merge, &h.root, Some(vec![])),
    ] {
        let result = GitVcs::default().commits_between(&repo, base, tip).unwrap();
        match expected {
            None => {
                assert_eq!(result.len(), 3, "{label}");
                assert_eq!(result.last(), Some(&h.merge), "{label}");
                assert!(result.contains(&h.main) && result.contains(&h.side), "{label}: {result:?}");
            }
            Some(expected) => assert_eq!(result, expected, "{label}"),
        }
    }
    for (label, base, tip) in [("unknown base", unknown(), h.merge.clone()), ("unknown tip", h.root.clone(), unknown())] {
        assert!(matches!(GitVcs::default().commits_between(&repo, &base, &tip), Err(VcsError::Failed(_))), "{label}");
    }
}

#[test]
fn first_parent_line() {
    let tmp = TempDir::new("first-parent-line");
    let repo = init_repo(&tmp.join("repo"));
    let h = history(&repo);
    for (label, base, tip, expected) in [
        ("merge excludes side", &h.root, &h.merge, vec![h.main.clone(), h.merge.clone()]),
        ("non-ancestor", &h.side, &h.merge, vec![h.main.clone(), h.merge.clone()]),
        ("base reaches main through second parent", &h.second_parent_base, &h.merge, vec![h.merge.clone()]),
        ("same", &h.merge, &h.merge, vec![]),
    ] {
        assert_eq!(GitVcs::default().first_parent_line(&repo, base, tip).unwrap(), expected, "{label}");
    }
    for (label, base, tip) in [("unknown base", unknown(), h.merge.clone()), ("unknown tip", h.root.clone(), unknown())] {
        assert!(matches!(GitVcs::default().first_parent_line(&repo, &base, &tip), Err(VcsError::Failed(_))), "{label}");
    }
}

#[test]
fn merge_base() {
    let tmp = TempDir::new("merge-base");
    let repo = init_repo(&tmp.join("repo"));
    let h = history(&repo);
    for (label, a, b, expected) in [
        ("fork", &h.main, &h.side, Some(h.root.clone())),
        ("ancestor", &h.main, &h.merge, Some(h.main.clone())),
        ("unrelated", &h.root, &h.other, None),
    ] {
        assert_eq!(GitVcs::default().merge_base(&repo, a, b).unwrap(), expected, "{label}");
    }
    for (label, a, b) in [("unknown first", unknown(), h.root.clone()), ("unknown second", h.root.clone(), unknown())] {
        assert!(matches!(GitVcs::default().merge_base(&repo, &a, &b), Err(VcsError::Failed(_))), "{label}");
    }
}

#[test]
fn is_ancestor() {
    let tmp = TempDir::new("is-ancestor");
    let repo = init_repo(&tmp.join("repo"));
    let h = history(&repo);
    for (label, a, b, expected) in [
        ("parent", &h.root, &h.merge, true), ("second parent", &h.side, &h.merge, true),
        ("same", &h.root, &h.root, true), ("reverse", &h.merge, &h.root, false),
        ("unrelated", &h.other, &h.root, false),
    ] {
        assert_eq!(GitVcs::default().is_ancestor(&repo, a, b).unwrap(), expected, "{label}");
    }
    for (label, a, b) in [("unknown first", unknown(), h.root.clone()), ("unknown second", h.root.clone(), unknown())] {
        assert!(matches!(GitVcs::default().is_ancestor(&repo, &a, &b), Err(VcsError::Failed(_))), "{label}");
    }
}

#[test]
fn change_identity() {
    let tmp = TempDir::new("change-identity");
    let repo = init_repo(&tmp.join("repo"));
    let empty_tree = tree(&repo, &[]);
    let before = tree(&repo, &[("é.txt", "one\ntwo\nthree\nfour\nfive\nsix\nseven\n\nold\n\nnine\nten\neleven\ntwelve\nthirteen\nfourteen\nfifteen\n")]);
    let after = tree(&repo, &[("é.txt", "one\ntwo\nthree\nfour\nfive\nsix\nseven\n\nnew\n\nnine\nten\neleven\ntwelve\nthirteen\nfourteen\nfifteen\n")]);
    let before_other = tree(&repo, &[("é.txt", "one\ntwo\nthree\nfour\nfive\nsix\nseven\n\nold\n\nnine\nten\neleven\ntwelve\nthirteen\nfourteen\nfifteen\n"), ("other", "z\n")]);
    let after_other = tree(&repo, &[("é.txt", "one\ntwo\nthree\nfour\nfive\nsix\nseven\n\nnew\n\nnine\nten\neleven\ntwelve\nthirteen\nfourteen\nfifteen\n"), ("other", "z\n")]);
    let root = commit(&repo, &before, &[], b"root\n", false);
    let other_root = commit(&repo, &before_other, &[], b"other\n", true);
    let changed = commit(&repo, &after, &[&root], b"change\n", false);
    let changed_other = commit(&repo, &after_other, &[&other_root], b"different message\n", true);
    let different = commit(&repo, &tree(&repo, &[("é.txt", "different\n")]), &[&root], b"different\n", false);
    let unchanged = commit(&repo, &before, &[&root], b"empty\n", false);
    let empty_root = commit(&repo, &empty_tree, &[], b"empty root\n", false);
    let addition = commit(&repo, &before, &[&empty_root], b"addition\n", false);
    let side = commit(&repo, &before_other, &[&root], b"side\n", false);
    let merge = commit(&repo, &after_other, &[&changed, &side], b"merge\n", false);
    let empty_merge = commit(&repo, &after, &[&changed, &side], b"empty merge\n", false);
    let header_root = commit(&repo, &tree(&repo, &[("f", "-- x\n")]), &[], b"header root\n", false);
    let header = commit(&repo, &tree(&repo, &[("f", "++ y\n")]), &[&header_root], b"header\n", false);
    let removal = commit(&repo, &tree(&repo, &[("f", "")]), &[&header_root], b"removal\n", false);
    let blank_root = commit(&repo, &tree(&repo, &[("f", "")]), &[], b"blank\n", false);
    let header_addition = commit(&repo, &tree(&repo, &[("f", "++ y\n")]), &[&blank_root], b"addition\n", false);
    for (label, id) in [
        ("change", &changed), ("same change other base and metadata", &changed_other), ("different", &different),
        ("unchanged tree", &unchanged), ("root", &root), ("empty root", &empty_root), ("root addition", &addition),
        ("merge first parent", &merge), ("side", &side), ("empty merge", &empty_merge),
        ("header-like lines", &header), ("removal only", &removal), ("addition only", &header_addition),
    ] {
        assert_eq!(GitVcs::default().change_identity(&repo, id).unwrap(), patch_id(&repo, id), "{label}");
    }
    assert_eq!(patch_id(&repo, &changed), patch_id(&repo, &changed_other), "fixture: same change");
    assert_ne!(patch_id(&repo, &changed), patch_id(&repo, &different), "fixture: different change");
    assert_eq!(patch_id(&repo, &unchanged), None);
    assert_eq!(patch_id(&repo, &root), patch_id(&repo, &addition));
    assert_eq!(patch_id(&repo, &empty_root), None);
    assert_eq!(patch_id(&repo, &merge), patch_id(&repo, &side));
    assert_eq!(patch_id(&repo, &empty_merge), None);
    assert_ne!(patch_id(&repo, &header), patch_id(&repo, &removal));
    assert_ne!(patch_id(&repo, &header), patch_id(&repo, &header_addition));
    assert!(matches!(GitVcs::default().change_identity(&repo, &unknown()), Err(VcsError::Failed(_))), "unknown");
    let expected = patch_id(&repo, &changed);
    for (key, value) in [
        ("diff.noprefix", "true"), ("diff.mnemonicPrefix", "true"), ("diff.algorithm", "histogram"),
        ("diff.renames", "copies"), ("color.ui", "always"), ("core.quotePath", "false"),
        ("diff.suppressBlankEmpty", "true"), ("diff.context", "10"), ("core.bigFileThreshold", "1"),
    ] { git(&repo, &["config", key, value]); }
    assert_eq!(GitVcs::default().change_identity(&repo, &changed).unwrap(), expected, "hostile config");
    std::fs::write(repo.join(".gitattributes"), "*.txt binary\n").unwrap();
    assert_eq!(GitVcs::default().change_identity(&repo, &changed).unwrap(), expected, "uncommitted attributes");
    let output = Command::new(std::env::current_exe().unwrap())
        .args(["--exact", "git_vcs_commit_reads::child_change_identity_hostile_environment", "--nocapture"])
        .env("CCVCSLIB_PATCH_CHILD_REPO", &repo).env("CCVCSLIB_PATCH_CHILD_COMMIT", &changed.0)
        .env("CCVCSLIB_PATCH_CHILD_EXPECTED", expected.unwrap())
        .env("GIT_DIFF_OPTS", "-u9")
        .env("GIT_CONFIG_PARAMETERS", "'core.quotePath'='false' 'diff.suppressBlankEmpty'='true'")
        .env("GIT_CONFIG_COUNT", "1").env("GIT_CONFIG_KEY_0", "core.bigFileThreshold").env("GIT_CONFIG_VALUE_0", "1")
        .output().unwrap();
    assert!(output.status.success(), "hostile environment: {}{}", String::from_utf8_lossy(&output.stdout), String::from_utf8_lossy(&output.stderr));
    assert!(String::from_utf8_lossy(&output.stdout).contains("1 passed"), "child test did not run");
}

#[test]
fn child_change_identity_hostile_environment() {
    let Some(repo) = std::env::var_os("CCVCSLIB_PATCH_CHILD_REPO") else { return; };
    let id = Revision(std::env::var("CCVCSLIB_PATCH_CHILD_COMMIT").unwrap());
    let expected = std::env::var("CCVCSLIB_PATCH_CHILD_EXPECTED").unwrap();
    assert_eq!(GitVcs::default().change_identity(Path::new(&repo), &id).unwrap(), Some(expected));
}

#[test]
fn series_comparison() {
    let tmp = TempDir::new("series-comparison");
    let repo = init_repo(&tmp.join("repo"));
    let base_text = "line 01\nline 02\nline 03\nline 04\nline 05\nline 06\nline 07\nline 08\nline 09\nline 10\nline 11\nline 12\nline 13\nline 14\nline 15\nline 16\nline 17\nline 18\nline 19\nline 20\n";
    let first_text = base_text.replacen("line 01\n", "line 01 first\n", 1);
    let old_text = first_text.replacen("line 10\n", "line 10 old\n", 1);
    let new_text = first_text.replacen("line 10\n", "line 10 new\n", 1);
    let base = commit(&repo, &tree(&repo, &[("f", base_text)]), &[], b"base\n", false);
    let first = commit(&repo, &tree(&repo, &[("f", &first_text)]), &[&base], b"first\n", false);
    let old = commit(&repo, &tree(&repo, &[("f", &old_text)]), &[&first], b"second\n", false);
    let new_first = commit(&repo, &tree(&repo, &[("f", &first_text)]), &[&base], b"first\n", false);
    let new = commit(&repo, &tree(&repo, &[("f", &new_text)]), &[&new_first], b"second\n", false);
    git(&repo, &["config", "color.ui", "always"]);
    let range = |tip: &Revision| SeriesRange { base: base.clone(), tip: tip.clone() };
    let text = GitVcs::default().series_comparison(&repo, range(&old), range(&new)).unwrap();
    for (label, marker) in [("unchanged", " = "), ("changed", " ! ")] {
        assert!(text.contains(marker), "{label}: {text:?}");
    }
    assert!(text.contains("    -+line 10 old\n    ++line 10 new\n"), "old-to-new direction: {text:?}");
    assert!(!text.contains("\x1b["), "no ANSI color: {text:?}");
    let mut invalid_text = new_text.as_bytes().to_vec();
    invalid_text.insert(new_text.find("line 10 new").unwrap() + "line 10 ".len(), 0xff);
    let blob = output_id(run_git(&repo, &["hash-object", "-w", "--stdin"], &invalid_text, &[]));
    let invalid_tree = output_id(run_git(&repo, &["mktree", "-z"], format!("100644 blob {}\tf\0", blob.0).as_bytes(), &[]));
    let invalid = commit(&repo, &invalid_tree, &[&new_first], b"second\n", false);
    let text = GitVcs::default().series_comparison(&repo, range(&old), range(&invalid)).unwrap();
    assert!(text.contains(" ! ") && text.contains('\u{fffd}'), "non-UTF-8 diff line: {text:?}");
    for (label, old_range, new_range) in [
        ("unknown old tip", range(&unknown()), range(&new)),
        ("unknown new tip", range(&old), range(&unknown())),
        ("unknown base", SeriesRange { base: unknown(), tip: old.clone() }, range(&new)),
    ] {
        assert!(matches!(GitVcs::default().series_comparison(&repo, old_range, new_range), Err(VcsError::Failed(_))), "{label}");
    }
}
