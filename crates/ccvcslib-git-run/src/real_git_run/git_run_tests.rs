// codechi:test zit
use crate::{stop_test_repo, CallScope, RealGitRun, ShortenedGitBoundsReset, TempDir, SHORTENED_GIT_BOUNDS};
use ccvcslib_data::{CallControl, CancelHandle, GitEnvPolicy, VcsError};
use ccvcslib_run_api::{
    git_run_contract, GitAsked, GitLimit, GitLockPathsRequest, GitReply, GitRequest, GitRun, GitRunFixture, GitScripted,
};
use std::io::Write;
use std::path::{Path, PathBuf};
use std::time::Duration;

struct Repository(TempDir);

impl GitRunFixture for Repository {
    type Runner = RealGitRun;

    fn cwd(&self) -> &Path {
        &self.0.path
    }

    fn runner(&self, _: Vec<GitScripted>) -> Self::Runner {
        RealGitRun
    }

    fn asked(&self, _: &Self::Runner) -> Option<Vec<GitAsked>> {
        None
    }

    fn short_bounds(&self, check: impl FnOnce()) {
        let _reset = ShortenedGitBoundsReset;
        SHORTENED_GIT_BOUNDS.set(Some((Duration::from_millis(200), Duration::from_secs(2))));
        check();
    }

    fn under(&self, control: &CallControl, check: impl FnOnce()) -> Option<Vec<PathBuf>> {
        let scope = CallScope::enter(control);
        check();
        Some(scope.locks_left())
    }

    fn leave_lock(&self, lock: &Path, stop: &CancelHandle) {
        std::fs::write(lock, []).unwrap();
        stop.cancel();
        CallScope::check();
    }
}

#[test]
fn real_git_run_meets_contract() {
    let repo = Repository(TempDir::new("run-contract"));
    stop_test_repo(repo.cwd());
    git_run_contract(&repo);
}

#[test]
fn object_heads_nonzero_exit() {
    let repo = Repository(TempDir::new("heads-exit"));
    stop_test_repo(repo.cwd());
    let req = GitRequest::new(
        repo.cwd(), &["cat-file", "--batch", "--no-such-option"], GitEnvPolicy::Lifecycle, &[],
        Some(b"0000000000000000000000000000000000000000\n"), GitLimit::Unlimited,
    );
    let Err(VcsError::Failed(failure)) = RealGitRun.object_heads(&req, 4) else {
        panic!("expected a failed cat-file exit");
    };
    assert_eq!(failure.exit_status, Some(129));
    assert_eq!(failure.args, ["cat-file", "--batch", "--no-such-option"]);
    assert_eq!(failure.signal, None);
    assert_eq!(failure.os_error, None);
    let GitReply::Exit { stderr, .. } = RealGitRun.reply(&req).unwrap() else {
        panic!("expected git to reject the option");
    };
    assert_eq!(failure.message, stderr.trim());
}

#[test]
fn object_heads_drains_after_cut_error() {
    let repo = Repository(TempDir::new("heads-drain"));
    stop_test_repo(repo.cwd());
    let request = |args: &[&str], input: &[u8]| {
        GitRequest::new(repo.cwd(), args, GitEnvPolicy::Lifecycle, &[], Some(input), GitLimit::Unlimited)
    };
    let write = request(&["hash-object", "-w", "--stdin"], &vec![b'x'; 2_000_000]);
    let GitReply::Ok(id) = RealGitRun.reply(&write).unwrap() else {
        panic!("could not store the large blob");
    };
    let mut ids = b"0000000000000000000000000000000000000000\n".to_vec();
    ids.extend(id);
    assert_eq!(
        RealGitRun.object_heads(&request(&["cat-file", "--batch"], &ids), 4),
        Err(VcsError::Failed("cat-file: missing object".into())),
    );
}

#[test]
fn real_git_run_other_entry_points() {
    let repo = Repository(TempDir::new("run-entry-points"));
    stop_test_repo(repo.cwd());
    writeln!(
        std::fs::OpenOptions::new().append(true).open(repo.cwd().join(".git/config")).unwrap(),
        "\n[user]\n\tname = repository user"
    ).unwrap();

    let request = |args: &[&str]| GitRequest {
        cwd: repo.cwd().to_owned(),
        args: args.iter().map(Into::into).collect(),
        policy: GitEnvPolicy::Lifecycle,
        env: vec![],
        stdin: None,
        limit: GitLimit::Bounded,
        control: None,
    };
    let rows = [
        "counted UTF-8 characters",
        "counted non-UTF-8 argument",
        "object heads non-UTF-8 argument",
        "signing with stdin",
        "signing without stdin",
        "missing hook",
        "no config outside repository",
        "lock paths with deadline",
        "lock paths unarmed",
    ];
    for name in rows {
        match name {
            "counted UTF-8 characters" => {
                let result = RealGitRun.counted(&request(&["-c", "alias.say=!printf 'héllo'", "say"]));
                let (status, count, stderr) = result.unwrap_or_else(|error| panic!("{name}: {error:?}"));
                assert!(status.success(), "{name}: {status}");
                assert_eq!(count, 5, "{name}");
                assert_eq!(stderr, b"", "{name}");
            }
            "counted non-UTF-8 argument" => {
                #[cfg(unix)]
                {
                    use std::os::unix::ffi::OsStringExt;
                    let mut req = request(&["-c", "alias.mark=!printf x > counted-ran", "mark"]);
                    req.args.push(std::ffi::OsString::from_vec(vec![0xff]));
                    assert_eq!(
                        RealGitRun.counted(&req),
                        Err(VcsError::Failed("argument is not UTF-8".into())),
                        "{name}"
                    );
                    assert!(!repo.cwd().join("counted-ran").exists(), "{name}: git ran");
                }
            }
            "object heads non-UTF-8 argument" => {
                #[cfg(unix)]
                {
                    use std::os::unix::ffi::OsStringExt;
                    let mut req = request(&["-c", "alias.mark=!printf x > heads-ran", "mark"]);
                    req.args.push(std::ffi::OsString::from_vec(vec![0xff]));
                    assert_eq!(
                        RealGitRun.object_heads(&req, 1),
                        Err(VcsError::Failed("argument is not UTF-8".into())),
                        "{name}"
                    );
                    assert!(!repo.cwd().join("heads-ran").exists(), "{name}: git ran");
                }
            }
            "signing with stdin" | "signing without stdin" => {
                let mut req = request(&["-c", "alias.echo-input=!cat", "echo-input"]);
                if name == "signing with stdin" {
                    req.stdin = Some(b"a\0\xff\n".to_vec());
                }
                let expected = if name == "signing with stdin" { b"a\0\xff\n".to_vec() } else { vec![] };
                assert_eq!(RealGitRun.signing(&req), Ok(GitReply::Ok(expected)), "{name}");
            }
            "missing hook" => {
                let hooks = repo.cwd().join(".git").join("empty-hooks");
                std::fs::create_dir(&hooks).unwrap();
                let result = RealGitRun.hook(&request(&[
                    "-c", &format!("core.hooksPath={}", hooks.display()), "hook", "run", "--ignore-missing", "pre-commit",
                ]));
                let output = result.unwrap_or_else(|error| panic!("{name}: {error:?}"));
                assert_eq!(output.status.code(), Some(0), "{name}");
                assert_eq!(output.stdout, b"", "{name}");
            }
            "no config outside repository" => {
                let result = RealGitRun.no_config(&request(&["config", "--get", "user.name"]));
                assert!(matches!(result, Ok(GitReply::Exit { status: Some(1), .. })), "{name}: {result:?}");
            }
            "lock paths with deadline" | "lock paths unarmed" => {
                let armed = name == "lock paths with deadline";
                let req = GitLockPathsRequest {
                    policy: GitEnvPolicy::Lifecycle,
                    dir: if armed { repo.cwd().to_owned() } else { repo.cwd().join("missing") },
                    index: true,
                    refs: vec![],
                    shallow: false,
                    config: false,
                    config_worktree: false,
                    control: armed.then(|| CallControl::default().deadline(Duration::from_secs(3600))),
                };
                let paths = RealGitRun.lock_paths(&req).unwrap_or_else(|error| panic!("{name}: {error:?}"));
                let expected = if armed {
                    vec![repo.cwd().join(".git").canonicalize().unwrap().join("index.lock")]
                } else {
                    vec![]
                };
                let actual: Vec<_> = paths.iter().map(|path| {
                    path.parent().unwrap().canonicalize().unwrap().join(path.file_name().unwrap())
                }).collect();
                assert_eq!(actual, expected, "{name}");
            }
            _ => unreachable!("unknown row: {name}"),
        }
    }
}
