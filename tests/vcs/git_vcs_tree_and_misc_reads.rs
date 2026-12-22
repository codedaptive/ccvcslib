// codechi:test zit
//! Tree entries, hooks, trailers, object disk usage and listing sizes against real git.

use std::fs;
use std::io::Write;
use std::path::Path;
use std::process::{Command, Stdio};

use ccvcslib::{GitVcs, HooksFolder, Listing, Revision, RevisionEntryKind, TreeEntry, Vcs, VcsError};
use crate::git_fixture::{assert_index_unchanged, commit_all, git_out, stale_file_and_index_snapshot};
use crate::test_repo::{add_worktree, git, init_repo, TempDir};

#[test]
fn tree_entry() {
    use RevisionEntryKind::{ExecutableFile, File, Folder, Link, NestedRepository};
    let tmp = TempDir::new("tree-entry");
    let repo = init_repo(&tmp.join("repo"));
    fs::create_dir_all(repo.join("a/b")).unwrap();
    for (path, content) in [("file", "file\n"), ("-x", "dash\n"), ("exec", "exec\n"), ("a/b/f", "nested\n"), ("link-source", "file")] {
        fs::write(repo.join(path), content).unwrap();
    }
    let pinned = git_out(&repo, &["rev-parse", "HEAD"]);
    let link = git_out(&repo, &["hash-object", "-w", "link-source"]);
    git(&repo, &["add", "-A"]);
    git(&repo, &["update-index", "--chmod=+x", "exec"]);
    git(&repo, &["update-index", "--add", "--cacheinfo", &format!("120000,{link},link")]);
    git(&repo, &["update-index", "--add", "--cacheinfo", &format!("160000,{pinned},sub")]);
    #[cfg(unix)]
    let (non_utf8, blob) = {
        use std::ffi::{OsStr, OsString};
        use std::os::unix::ffi::OsStrExt;
        let name = OsStr::from_bytes(b"caf\xe9");
        let blob = git_out(&repo, &["hash-object", "-w", "file"]);
        let mut entry = OsString::from(format!("100644,{blob},"));
        entry.push(name);
        let out = Command::new("git").args(["update-index", "--add", "--cacheinfo"]).arg(entry)
            .current_dir(&repo).env_remove("GIT_DIR").env_remove("GIT_WORK_TREE")
            .env_remove("GIT_INDEX_FILE").env_remove("GIT_COMMON_DIR").output().unwrap();
        assert!(out.status.success(), "{}", String::from_utf8_lossy(&out.stderr));
        (name, blob)
    };
    git(&repo, &["commit", "-q", "-m", "entries"]);
    let commit = Revision(git_out(&repo, &["rev-parse", "HEAD"]));
    let tree = Revision(git_out(&repo, &["rev-parse", "HEAD^{tree}"]));
    let id = |path: &str| Revision(git_out(&repo, &["rev-parse", &format!("HEAD:{path}")]));
    let rows = [
        ("file", Some(TreeEntry { id: id("file"), kind: File })),
        ("-x", Some(TreeEntry { id: id("-x"), kind: File })),
        ("exec", Some(TreeEntry { id: id("exec"), kind: ExecutableFile })),
        ("link", Some(TreeEntry { id: Revision(link), kind: Link })),
        ("sub", Some(TreeEntry { id: Revision(pinned), kind: NestedRepository })),
        ("a", Some(TreeEntry { id: id("a"), kind: Folder })),
        ("a/b/f", Some(TreeEntry { id: id("a/b/f"), kind: File })),
        ("absent", None),
    ];
    let rows = rows.into_iter().map(|(path, expected)| (Path::new(path), expected));
    #[cfg(unix)]
    let rows = rows.chain(std::iter::once((Path::new(non_utf8), Some(TreeEntry { id: Revision(blob), kind: File }))));
    for (path, expected) in rows {
        for root in [&commit, &tree] {
            assert_eq!(GitVcs::default().tree_entry(&repo, root, path), Ok(expected.clone()), "{path:?}, {root:?}");
        }
    }
    let Err(VcsError::Failed(failure)) = GitVcs::default().tree_entry(&repo, &Revision("0000000000000000000000000000000000000000".into()), Path::new("file")) else { panic!("unknown id was not rejected") };
    assert_eq!(failure.exit_status, Some(128));
}

#[test]
fn hooks_folder() {
    let tmp = TempDir::new("hooks-folder");
    let repo = init_repo(&tmp.join("repo"));
    let wt = tmp.join("wt");
    add_worktree(&repo, &wt);
    let default = HooksFolder { folder: repo.join(".git/hooks"), configured: None };
    for dir in [&repo, &wt, &repo.join("src/deep")] {
        assert_eq!(GitVcs::default().hooks_folder(dir), Ok(default.clone()), "{}", dir.display());
    }
    let custom = tmp.join("custom-hooks");
    let value = custom.to_str().unwrap().to_owned();
    git(&repo, &["config", "core.hooksPath", &value]);
    assert_eq!(GitVcs::default().hooks_folder(&repo), Ok(HooksFolder { folder: custom, configured: Some(value) }));
    git(&repo, &["config", "core.hooksPath", "myhooks"]);
    assert_eq!(GitVcs::default().hooks_folder(&repo.join("src")), Ok(HooksFolder { folder: repo.join("myhooks"), configured: Some("myhooks".into()) }));
    let bare = tmp.join("bare");
    fs::create_dir(&bare).unwrap();
    git(&bare, &["init", "--bare", "-q"]);
    crate::test_repo::own_config(&bare);
    git(&bare, &["config", "core.hooksPath", "myhooks"]);
    assert_eq!(GitVcs::default().hooks_folder(&bare), Ok(HooksFolder { folder: bare.join("myhooks"), configured: Some("myhooks".into()) }));
}

#[test]
fn message_trailers() {
    if std::env::var_os("CCVCSLIB_TRAILERS_CHILD").is_some() {
        assert_eq!(GitVcs::default().message_trailers(Path::new("/no-such-trailer-repo"), "subject\n\nKey# v\n"), Ok(vec![]));
        return;
    }
    let tmp = TempDir::new("trailers");
    let repo = init_repo(&tmp.join("repo"));
    git(&repo, &["config", "trailer.separators", "#"]);
    let missing = tmp.join("missing");
    for (dir, message, expected) in [
        (&repo, "subject\n\nFirst: one\nSecond: two\n", vec![("First", "one"), ("Second", "two")]),
        (&repo, "subject\n\nKey: v\n  folded\n", vec![("Key", "v folded")]),
        (&repo, "subject\n\n---\n\nKey: v\n", vec![("Key", "v")]),
        (&repo, "subject\n\nno trailers here\n", vec![]),
        (&repo, "subject\n\nKey# v\n", vec![]),
        (&missing, "subject\n\nKey: v\n", vec![("Key", "v")]),
    ] {
        let expected: Vec<(String, String)> = expected.into_iter().map(|(k, v)| (k.into(), v.into())).collect();
        assert_eq!(GitVcs::default().message_trailers(dir, message), Ok(expected), "{message:?}");
    }
    fs::write(tmp.join(".gitconfig"), "[trailer]\n\tseparators = \"#\"\n").unwrap();
    assert_eq!(git_out(&tmp.path, &["config", "--file", tmp.join(".gitconfig").to_str().unwrap(), "--get", "trailer.separators"]), "#");
    for mode in ["global", "system"] {
        let mut child = Command::new(std::env::current_exe().unwrap());
        child.args(["--exact", "git_vcs_tree_and_misc_reads::message_trailers", "--nocapture"])
            .env("CCVCSLIB_TRAILERS_CHILD", "1");
        if mode == "global" {
            child.env("HOME", &tmp.path).env("XDG_CONFIG_HOME", &tmp.path).env_remove("GIT_CONFIG_GLOBAL");
        } else {
            child.env("GIT_CONFIG_SYSTEM", tmp.join(".gitconfig")).env_remove("GIT_CONFIG_NOSYSTEM");
        }
        let out = child.output().unwrap();
        let stdout = String::from_utf8_lossy(&out.stdout);
        assert!(out.status.success() && stdout.contains("1 passed"), "{mode}: {stdout}{}", String::from_utf8_lossy(&out.stderr));
    }
}

#[test]
fn bytes_only_reached_by() {
    let tmp = TempDir::new("disk-usage");
    let missing = tmp.join("missing");
    let vcs = GitVcs::default();
    assert_eq!(vcs.bytes_only_reached_by(&missing, &[]), Ok(0));
    let repo = init_repo(&tmp.join("repo"));
    git(&repo, &["branch", "-M", "main"]);
    git(&repo, &["branch", "shared"]);
    git(&repo, &["checkout", "-q", "-b", "side"]);
    fs::write(repo.join("unique"), "unique object\n").unwrap();
    let commit = commit_all(&repo, "side commit");
    let tree = git_out(&repo, &["rev-parse", "HEAD^{tree}"]);
    let blob = git_out(&repo, &["rev-parse", "HEAD:unique"]);
    git(&repo, &["checkout", "-q", "main"]);
    let mut child = Command::new("git").args(["cat-file", "--batch-check=%(objectsize:disk)"]).current_dir(&repo)
        .stdin(Stdio::piped()).stdout(Stdio::piped()).spawn().unwrap();
    write!(child.stdin.take().unwrap(), "{commit}\n{tree}\n{blob}\n").unwrap();
    let out = child.wait_with_output().unwrap();
    assert!(out.status.success());
    let expected: u64 = String::from_utf8(out.stdout).unwrap().lines().map(|s| s.parse::<u64>().unwrap()).sum();
    for (name, size) in [("refs/heads/shared", 0), ("refs/heads/side", expected)] {
        assert_eq!(vcs.bytes_only_reached_by(&repo, &[name.into()]), Ok(size), "{name}");
    }
    let name = "refs/heads/nope";
    let Err(VcsError::Failed(failure)) = vcs.bytes_only_reached_by(&repo, &[name.into()]) else { panic!("{name} was not refused") };
    assert!(failure.message.contains(name), "{}", failure.message);
}

fn plain_listing(repo: &Path, args: &[&str]) -> String {
    let out = Command::new("git").args(["--no-pager", "-c", "color.ui=false", "-c", "color.status=never"]).args(args).current_dir(repo).output().unwrap();
    assert!(out.status.success(), "git {args:?}: {}", String::from_utf8_lossy(&out.stderr));
    String::from_utf8(out.stdout).unwrap()
}

#[test]
fn listing_size() {
    let tmp = TempDir::new("listing-size");
    let repo = init_repo(&tmp.join("repo"));
    git(&repo, &["branch", "-M", "named-branch"]);
    let vcs = GitVcs::default();
    assert_eq!(vcs.listing_size(&repo, Listing::Status), Ok(61));
    let base = Revision(git_out(&repo, &["rev-parse", "HEAD"]));
    fs::write(repo.join("README.md"), "é 日本\n").unwrap();
    let tip = Revision(commit_all(&repo, "unicode"));
    fs::write(repo.join("README.md"), "é staged 日本\n").unwrap();
    git(&repo, &["add", "README.md"]);
    fs::write(repo.join("README.md"), "é staged and unstaged 日本\n").unwrap();
    let script = tmp.join("external-diff");
    fs::write(&script, "#!/bin/sh\necho EXT\n").unwrap();
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        fs::set_permissions(&script, fs::Permissions::from_mode(0o755)).unwrap();
    }
    git(&repo, &["config", "color.ui", "always"]);
    git(&repo, &["config", "color.status", "always"]);
    git(&repo, &["config", "diff.external", script.to_str().unwrap()]);
    let range = format!("{}..{}", base.0, tip.0);
    let paths = vec!["README.md".to_owned()];
    let rows: Vec<(Listing, Vec<&str>)> = vec![
        (Listing::LogWithPatches { base: base.clone(), tip: tip.clone(), paths: paths.clone() }, vec!["log", "-p", "--no-color", "--no-ext-diff", &range, "--", "README.md"]),
        (Listing::Diff { from: base.clone(), to: tip.clone(), paths: paths.clone() }, vec!["diff", "--no-color", "--no-ext-diff", &base.0, &tip.0, "--", "README.md"]),
        (Listing::DiffToWorkingCopy { paths: paths.clone() }, vec!["diff", "--no-color", "--no-ext-diff", "HEAD", "--", "README.md"]),
        (Listing::Status, vec!["status", "--long"]),
    ];
    for (listing, args) in rows {
        let expected = plain_listing(&repo, &args);
        if !matches!(listing, Listing::Status) {
            assert!(expected.chars().count() < expected.len(), "unicode fixture: {expected}");
        }
        assert_eq!(vcs.listing_size(&repo, listing.clone()), Ok(u64::try_from(expected.chars().count()).unwrap()), "{listing:?}");
    }
}

macro_rules! listing_index_case {
    ($name:ident, $listing:expr) => {
        #[test]
        fn $name() {
            let tmp = TempDir::new("listing-index");
            let repo = init_repo(&tmp.join("repo"));
            let before = stale_file_and_index_snapshot(&repo);
            assert!(GitVcs::default().listing_size(&repo, $listing).is_ok());
            assert_index_unchanged(&repo, before, stringify!($name));
        }
    };
}

listing_index_case!(listing_size_status_index_unchanged, Listing::Status);
listing_index_case!(listing_size_diff_to_working_copy_index_unchanged, Listing::DiffToWorkingCopy { paths: vec!["README.md".into()] });
