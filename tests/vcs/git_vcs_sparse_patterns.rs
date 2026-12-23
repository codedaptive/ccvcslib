// codechi:test zit

use crate::test_repo::{add_worktree, git, init_repo, TempDir};
use ccvcslib::{CallControl, CancelHandle, GitVcs, SparsePatterns, Stop, Vcs, VcsError, VcsReads};
use std::path::Path;
use std::process::{Command, Output};
use std::time::Duration;

fn git_output(dir: &Path, args: &[&str]) -> Output {
    Command::new("git")
        .current_dir(dir)
        .args(args)
        .env("GIT_CONFIG_NOSYSTEM", "1")
        .env("GIT_CONFIG_GLOBAL", "/dev/null")
        .env_remove("GIT_DIR")
        .env_remove("GIT_WORK_TREE")
        .env_remove("GIT_INDEX_FILE")
        .env_remove("GIT_COMMON_DIR")
        .output().unwrap()
}

#[test]
fn sparse_patterns_match_git() {
    let tmp = TempDir::new("sparse-patterns-match");
    let main = init_repo(&tmp.join("main"));
    let linked = tmp.join("linked");
    add_worktree(&main, &linked);
    git(&main, &["sparse-checkout", "set", "z", "a", "b/c"]);
    git(&linked, &["sparse-checkout", "set", "--no-cone", "/only/"]);

    let no_cone = init_repo(&tmp.join("no-cone"));
    git(&no_cone, &["sparse-checkout", "set", "--no-cone", "x"]);
    std::fs::write(no_cone.join(".git/info/sparse-checkout"),
        b"\xef\xbb\xbf/bom\n# comment\n\n   \n/b/c/   \n\\#hash\n**/*.md\nend\\ \n!\n/\n!/x/\ncr\r\n\r\nlast").unwrap();

    let mismatch = init_repo(&tmp.join("mismatch"));
    git(&mismatch, &["sparse-checkout", "set", "--no-cone", "!/a/", "/b/*.txt"]);
    git(&mismatch, &["config", "--worktree", "core.sparseCheckoutCone", "true"]);

    let cone = ["/*", "!/*/", "/b/", "!/b/*/", "/a/", "/b/c/", "/z/"];
    let full = ["/bom", "", "/b/c/", "\\#hash", "**/*.md", "end\\ ", "!", "/", "!/x/", "cr", "", "last"];
    let mut answers = Vec::new();
    for (label, dir, expected, expected_cone) in [
        ("main cone", &main, cone.as_slice(), true),
        ("linked no-cone", &linked, ["/only/"].as_slice(), false),
        ("no-cone file", &no_cone, full.as_slice(), false),
        ("cone setting over full patterns", &mismatch, ["!/a/", "/b/*.txt"].as_slice(), true),
    ] {
        let list = git_output(dir, &["-c", "core.sparseCheckoutCone=false", "sparse-checkout", "list"]);
        assert!(list.status.success(), "{label}: {}", String::from_utf8_lossy(&list.stderr));
        let text = String::from_utf8(list.stdout).unwrap();
        let lines: Vec<String> = text.strip_suffix('\n').unwrap_or(&text).split('\n').map(str::to_owned).collect();
        let config = git_output(dir, &["config", "--type=bool", "--get", "core.sparseCheckoutCone"]);
        let git_cone = match config.status.code() {
            Some(0) => match config.stdout.as_slice() {
                b"true\n" => true,
                b"false\n" => false,
                other => panic!("{label}: unexpected git boolean {other:?}"),
            },
            Some(1) => false,
            _ => panic!("{label}: {}", String::from_utf8_lossy(&config.stderr)),
        };
        let literal = SparsePatterns { patterns: expected.iter().map(|s| (*s).to_owned()).collect(), cone: expected_cone };
        let answer = VcsReads::sparse_patterns(&GitVcs::default(), dir).unwrap();
        assert_eq!(lines, literal.patterns, "git patterns: {label}");
        assert_eq!(git_cone, literal.cone, "git cone: {label}");
        assert_eq!(answer.patterns, lines, "patterns: {label}");
        assert_eq!(answer.cone, git_cone, "cone: {label}");
        assert_eq!(answer, literal, "literal: {label}");
        answers.push(answer);
    }
    assert_ne!(answers[0], answers[1], "main and linked have distinct sparse settings");
}

#[test]
fn sparse_patterns_alone_rows() {
    let tmp = TempDir::new("sparse-patterns-alone");
    let disabled = init_repo(&tmp.join("disabled"));
    git(&disabled, &["sparse-checkout", "set", "z", "a", "b/c"]);
    let file = disabled.join(".git/info/sparse-checkout");
    let before = std::fs::read(&file).unwrap();
    git(&disabled, &["sparse-checkout", "disable"]);
    assert!(file.exists());
    assert_eq!(std::fs::read(&file).unwrap(), before);

    let fresh = init_repo(&tmp.join("fresh"));
    assert!(!fresh.join(".git/info/sparse-checkout").exists());
    let unset = init_repo(&tmp.join("unset"));
    git(&unset, &["sparse-checkout", "set", "z", "a", "b/c"]);
    git(&unset, &["config", "--worktree", "--unset", "core.sparseCheckoutCone"]);
    let invalid = init_repo(&tmp.join("invalid"));
    git(&invalid, &["config", "core.sparseCheckoutCone", "maybe"]);
    let sub = fresh.join("sub");
    std::fs::create_dir(&sub).unwrap();

    for (label, dir, expected) in [
        ("disabled", &disabled, Some(SparsePatterns {
            patterns: ["/*", "!/*/", "/b/", "!/b/*/", "/a/", "/b/c/", "/z/"].map(str::to_owned).to_vec(), cone: true,
        })),
        ("fresh", &fresh, Some(SparsePatterns { patterns: vec![], cone: false })),
        ("unset", &unset, Some(SparsePatterns {
            patterns: ["/*", "!/*/", "/b/", "!/b/*/", "/a/", "/b/c/", "/z/"].map(str::to_owned).to_vec(), cone: false,
        })),
        ("invalid", &invalid, None),
        ("subfolder", &sub, None),
    ] {
        let answer = Vcs::sparse_patterns(&GitVcs::default(), dir);
        match (label, expected) {
            ("invalid", _) => {
                let Err(VcsError::Failed(failure)) = answer else { panic!("{label}: {answer:?}"); };
                assert!(failure.message.contains("bad boolean config value 'maybe' for 'core.sparsecheckoutcone'"), "{failure:?}");
                assert_eq!(failure.exit_status, Some(128));
            }
            ("subfolder", _) => assert_eq!(answer, Err(VcsError::Failed("no .git of its own".into())), "{label}"),
            ("disabled", Some(value)) => assert_eq!(answer.unwrap().patterns, value.patterns, "{label}"),
            (_, Some(value)) => assert_eq!(answer, Ok(value), "{label}"),
            _ => unreachable!(),
        }
    }
}

#[test]
fn sparse_patterns_stops_before_reading() {
    let tmp = TempDir::new("sparse-patterns-stopped");
    let repo = init_repo(&tmp.join("repo"));
    git(&repo, &["sparse-checkout", "set", "z", "a", "b/c"]);
    assert!(repo.join(".git/info/sparse-checkout").exists());
    let handle = CancelHandle::new();
    handle.cancel();
    for (label, control, stop) in [
        ("deadline", CallControl::default().deadline(Duration::ZERO), Stop::DeadlinePassed),
        ("cancelled", CallControl::default().cancel(&handle), Stop::Cancelled),
    ] {
        assert_eq!(Vcs::sparse_patterns(&GitVcs::default().under(control), &repo),
            Err(VcsError::Stopped { stop, locks_left: vec![] }), "{label}");
    }
}
