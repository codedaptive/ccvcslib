use crate::{GitAsked, GitRun, GitRunFixture, GitScripted};
use ccvcslib_data::{CallControl, CancelHandle};
use std::path::PathBuf;
use std::time::Duration;

pub(crate) fn git_run_scope_rows(fixture: &impl GitRunFixture) {
    let deadline = CallControl::default().deadline(Duration::from_secs(3600));
    for (name, control, expected) in [("unarmed", &CallControl::default(), false), ("armed", &deadline, true)] {
        let runner = fixture.runner(vec![GitScripted::Armed(expected)]);
        fixture.under(control, || assert_eq!(runner.armed(), expected, "{name}"));
        if let Some(asked) = fixture.asked(&runner) {
            assert!(matches!(asked.as_slice(), [GitAsked::Armed]), "{name}: recorded Armed");
        }
    }

    let lock = fixture.cwd().join("contract.lock");
    let watched = std::slice::from_ref(&lock);
    let runner = fixture.runner(vec![GitScripted::LocksLeft(vec![])]);
    let noted = fixture.under(&deadline, || {
        assert_eq!(runner.locks_left_after(watched, || 7), (7, vec![]), "no locks left");
    });
    if let Some(paths) = noted {
        assert!(paths.is_empty(), "no locks left: noted {paths:?}");
    }
    check_locks(fixture.asked(&runner), watched, "no locks left");

    let handle = CancelHandle::new();
    let runner = fixture.runner(vec![GitScripted::LocksLeft(watched.to_vec())]);
    let noted = fixture.under(&CallControl::default().cancel(&handle), || {
        let result = runner.locks_left_after(watched, || fixture.leave_lock(&lock, &handle));
        assert_eq!(result, ((), watched.to_vec()), "lock left");
    });
    if let Some(paths) = noted {
        assert_eq!(paths, watched, "stopped call notes it");
    }
    check_locks(fixture.asked(&runner), watched, "lock left");

    let program = if cfg!(windows) { r"C:\Program Files\Git\cmd\git.exe" } else { "/usr/bin/git" };
    let runner = fixture.runner(vec![GitScripted::Program(Ok(program.into()))]);
    let path = runner.program().unwrap_or_else(|error| panic!("program: {error:?}"));
    assert!(path.is_absolute(), "program: absolute path");
    assert_eq!(path.file_stem(), Some(std::ffi::OsStr::new("git")), "program: file stem");
    if let Some(asked) = fixture.asked(&runner) {
        assert!(matches!(asked.as_slice(), [GitAsked::Program]), "program: recorded Program");
    }
}

fn check_locks(asked: Option<Vec<GitAsked>>, watched: &[PathBuf], name: &str) {
    if let Some(asked) = asked {
        assert!(
            matches!(asked.as_slice(), [GitAsked::LocksLeftAfter(paths)] if paths == watched),
            "{name}: recorded watched paths"
        );
    }
}
