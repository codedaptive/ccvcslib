// codechi:test zit

#[cfg(unix)]
use crate::git_fixture::git_out;
use crate::shell_quote::shell_quote;
use crate::test_repo::{git, init_repo, TempDir};
#[cfg(unix)]
use crate::test_repo::hook;
use ccvcslib::{CallControl, GitVcs, Vcs, VcsError};
#[cfg(unix)]
use ccvcslib::{HookedCommit, RefValue, Revision};
use std::fs;
use std::path::Path;
use std::time::{Duration, SystemTime};

fn filter_fixture(repo: &Path, filter: &Path, marker: &Path) {
    fs::write(filter, format!("#!/bin/sh\ntouch {}\nsleep 5\ncat\n", shell_quote(marker))).unwrap();
    git(repo, &["config", "filter.wait.clean", &format!("sh {}", shell_quote(filter))]);
    git(repo, &["config", "filter.wait.required", "true"]);
    fs::write(repo.join(".gitattributes"), "README.md filter=wait\n").unwrap();
    let readme = repo.join("README.md");
    fs::write(&readme, "# changed\n").unwrap();
    fs::File::options().write(true).open(readme).unwrap().set_times(
        fs::FileTimes::new().set_modified(SystemTime::UNIX_EPOCH + Duration::from_secs(1_000_000_000)),
    ).unwrap();
}

#[derive(Clone, Copy)]
enum Case {
    ShortStuck,
    LongStuck,
    ShortTotal,
    LongTotal,
    ZeroStuck,
    ZeroTotal,
    Default,
    Plain,
}

fn tracked_changes_with_limits(case: Case) {
    let zero = match case {
        Case::ZeroStuck => Some(("zero_stuck", "stuck for 0 s (setting: CallControl::stuck_limit).")),
        Case::ZeroTotal => Some(("zero_total", "running for 0 s (setting: CallControl::total_limit).")),
        _ => None,
    };
    if let Some((name, reason)) = zero {
        if std::env::var_os("CCVCSLIB_ZERO_LIMIT_CHILD").is_none() {
            let output = std::process::Command::new(std::env::current_exe().unwrap())
                .args(["--exact", &format!("git_vcs_time_limits::{name}"), "--nocapture"])
                .env("CCVCSLIB_ZERO_LIMIT_CHILD", name)
                .output().unwrap();
            let stdout = String::from_utf8_lossy(&output.stdout);
            let stderr = String::from_utf8_lossy(&output.stderr);
            assert!(output.status.success(), "child failed: {stdout}\n{stderr}");
            assert!(stdout.contains(&format!("zero-limit child answered: {name}")), "child did not run: {stdout}");
            assert!(stderr.lines().any(|line| line.starts_with("[ccvcslib] git ")
                && line.contains(" was stopped: ") && line.ends_with(reason)), "unexpected stderr: {stderr}");
            return;
        }
    }
    let tmp = TempDir::new("time-limits");
    let repo = init_repo(&tmp.join("repo"));
    let marker = tmp.join("filter-started");
    let filter = tmp.join("filter");
    filter_fixture(&repo, &filter, &marker);

    let vcs = GitVcs::default();
    let short = Duration::from_secs(2);
    let long = Duration::from_secs(30);
    if matches!(case, Case::Default | Case::Plain) {
        let result = vcs.under(CallControl::default().stuck_limit(short).total_limit(long)).tracked_changes(&repo);
        assert!(matches!(result, Err(VcsError::Unavailable)), "{result:?}");
        assert!(marker.exists());
        fs::remove_file(&marker).unwrap();
    }
    let answer = match case {
        Case::ShortStuck => vcs.under(CallControl::default().stuck_limit(short).total_limit(long)).tracked_changes(&repo),
        Case::LongStuck => vcs.under(CallControl::default().stuck_limit(long).total_limit(long)).tracked_changes(&repo),
        Case::ShortTotal => vcs.under(CallControl::default().stuck_limit(long).total_limit(short)).tracked_changes(&repo),
        Case::LongTotal => vcs.under(CallControl::default().total_limit(long)).tracked_changes(&repo),
        Case::ZeroStuck => vcs.under(CallControl::default().stuck_limit(Duration::ZERO).total_limit(long)).tracked_changes(&repo),
        Case::ZeroTotal => vcs.under(CallControl::default().stuck_limit(long).total_limit(Duration::ZERO)).tracked_changes(&repo),
        Case::Default => vcs.under(CallControl::default()).tracked_changes(&repo),
        Case::Plain => vcs.tracked_changes(&repo),
    };
    if matches!(case, Case::ShortStuck | Case::ShortTotal | Case::ZeroStuck | Case::ZeroTotal) {
        assert!(matches!(answer, Err(VcsError::Unavailable)), "{answer:?}");
    } else {
        assert_eq!(answer, Ok(true));
    }
    if !matches!(case, Case::ZeroStuck | Case::ZeroTotal) {
        assert!(marker.exists(), "git did not read from the filter");
    }
    if let Some((name, _)) = zero {
        println!("zero-limit child answered: {name}");
    }
}

macro_rules! cases {
    ($($name:ident: $case:ident),+ $(,)?) => {
        $(#[test] fn $name() { tracked_changes_with_limits(Case::$case); })+
    };
}

cases! {
    short_stuck: ShortStuck,
    long_stuck: LongStuck,
    short_total: ShortTotal,
    long_total: LongTotal,
    zero_stuck: ZeroStuck,
    zero_total: ZeroTotal,
    default_after_short: Default,
    plain_after_short: Plain,
}

#[cfg(unix)]
#[test]
fn remote_refs_ignores_both_limits() {
    let tmp = TempDir::new("unlimited-time-limits");
    let repo = init_repo(&tmp.join("repo"));
    let remote = init_repo(&tmp.join("remote"));
    let head = Revision(git_out(&remote, &["rev-parse", "HEAD"]));
    let upload = tmp.join("upload-pack");
    let marker = tmp.join("upload-started");
    hook(&upload, &format!("#!/bin/sh\ntouch {}\nsleep 3\nexec git upload-pack \"$@\"\n", shell_quote(&marker)));
    git(&repo, &["remote", "add", "origin", remote.to_str().unwrap()]);
    git(&repo, &["config", "remote.origin.uploadpack", &shell_quote(&upload)]);
    let answer = GitVcs::default().under(
        CallControl::default().stuck_limit(Duration::from_secs(1)).total_limit(Duration::from_secs(1)),
    ).remote_refs(&repo, "origin", &["HEAD".into()]);
    assert_eq!(answer, Ok(vec![RefValue { name: "HEAD".into(), id: head }]));
    assert!(marker.exists());
}

#[cfg(unix)]
#[test]
#[ignore]
fn hook_question_child() {
    let repo = std::path::PathBuf::from(std::env::var_os("CCVCSLIB_LIMIT_REPO").unwrap());
    let started = std::path::PathBuf::from(std::env::var_os("CCVCSLIB_FILTER_MARKER").unwrap());
    let vcs = GitVcs::default();
    let answer = vcs.under(
        CallControl::default().stuck_limit(Duration::from_secs(1)).total_limit(Duration::from_secs(15)),
    ).tracked_changes(&repo);
    assert!(matches!(answer, Err(VcsError::Unavailable)), "{answer:?}");
    assert!(started.exists(), "short-limit filter did not start");
    fs::remove_file(&started).unwrap();
    assert_eq!(vcs.under(CallControl::default()).tracked_changes(&repo), Ok(true));
    assert!(started.exists(), "default-limit filter did not start");
    fs::remove_file(&started).unwrap();
    assert_eq!(vcs.under(
        CallControl::default().stuck_limit(Duration::from_secs(15)).total_limit(Duration::from_secs(15)),
    ).tracked_changes(&repo), Ok(true));
    assert!(started.exists(), "long-limit filter did not start");
    fs::write(std::env::var_os("CCVCSLIB_LIMIT_MARKER").unwrap(), "answered").unwrap();
}

#[cfg(unix)]
#[test]
fn hook_question_uses_its_own_time_limits() {
    let tmp = TempDir::new("hook-time-limits");
    let repo = init_repo(&tmp.join("repo"));
    let nested = init_repo(&tmp.join("nested"));
    let filter = tmp.join("filter");
    let started = tmp.join("filter-started");
    let answered = tmp.join("answered");
    filter_fixture(&nested, &filter, &started);
    hook(&repo.join(".git/hooks/pre-commit"), &format!(
        "#!/bin/sh\nunset GIT_DIR GIT_WORK_TREE GIT_INDEX_FILE GIT_COMMON_DIR\nCCVCSLIB_LIMIT_REPO={} CCVCSLIB_LIMIT_MARKER={} CCVCSLIB_FILTER_MARKER={} {} --exact git_vcs_time_limits::hook_question_child --include-ignored --test-threads=1\n",
        shell_quote(&nested), shell_quote(&answered), shell_quote(&started), shell_quote(&std::env::current_exe().unwrap()),
    ));
    let tree = Revision(git_out(&repo, &["rev-parse", "HEAD^{tree}"]));
    let head = Revision(git_out(&repo, &["rev-parse", "HEAD"]));
    let answer = GitVcs::default().under(
        CallControl::default().stuck_limit(Duration::from_secs(1)).total_limit(Duration::from_secs(2)),
    ).commit_with_hooks(&repo, &tree, &[head], "message", None, None);
    assert!(matches!(answer, Ok(HookedCommit::Committed { .. })), "{answer:?}");
    assert!(started.exists(), "nested git did not start the filter");
    assert_eq!(fs::read_to_string(answered).unwrap(), "answered");
}
