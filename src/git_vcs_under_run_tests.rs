// codechi:test zut
use crate::call_scope::CallScope;
use crate::{CallControl, CancelHandle, GitVcs, Stop, VcsError};
use std::cell::Cell;
use std::path::PathBuf;
use std::time::Duration;

const FAR: Duration = Duration::from_secs(3600);

fn stopped(stop: Stop, locks_left: Vec<PathBuf>) -> VcsError {
    VcsError::Stopped { stop, locks_left }
}

#[test]
fn unit_git_vcs_under_run_maps_each_stop() {
    let lock = PathBuf::from("/repo/.git/index.lock");
    let pre_cancelled = CancelHandle::new();
    pre_cancelled.cancel();
    let in_call = CancelHandle::new;
    let failed = || VcsError::Failed("git said no".into());
    let check: fn() = || {
        CallScope::check();
    };
    let note_failed_wait: fn() = CallScope::note_failed_wait;
    // (name, control, handle cancelled during the call, what the call does after cancelling, locks the call notes,
    // call's answer, expected, call ran)
    type Row = (&'static str, CallControl, Option<CancelHandle>, Option<fn()>, Vec<PathBuf>, Result<u8, VcsError>, Result<u8, VcsError>, bool);
    let rows: Vec<Row> = vec![
        ("default control, Ok", CallControl::default(), None, None, vec![], Ok(7), Ok(7), true),
        ("default control, Unavailable", CallControl::default(), None, None, vec![], Err(VcsError::Unavailable), Err(VcsError::Unavailable), true),
        ("default control, Failed", CallControl::default(), None, None, vec![], Err(failed()), Err(failed()), true),
        ("default control, NotAWorkingCopy", CallControl::default(), None, None, vec![], Err(VcsError::NotAWorkingCopy), Err(VcsError::NotAWorkingCopy), true),
        (
            "zero deadline runs nothing",
            CallControl::default().deadline(Duration::ZERO),
            None,
            None,
            vec![],
            Ok(7),
            Err(stopped(Stop::DeadlinePassed, vec![])),
            false,
        ),
        (
            "cancelled before the call runs nothing",
            CallControl::default().cancel(&pre_cancelled),
            None,
            None,
            vec![],
            Ok(7),
            Err(stopped(Stop::Cancelled, vec![])),
            false,
        ),
        ("cancelled during, Ok", CallControl::default(), Some(in_call()), None, vec![], Ok(7), Err(stopped(Stop::Cancelled, vec![])), true),
        (
            "cancelled during, Unavailable",
            CallControl::default(),
            Some(in_call()),
            None,
            vec![],
            Err(VcsError::Unavailable),
            Err(stopped(Stop::Cancelled, vec![])),
            true,
        ),
        (
            "cancelled during, Failed, stop found only after the call answered",
            CallControl::default(),
            Some(in_call()),
            None,
            vec![],
            Err(failed()),
            Err(stopped(Stop::Cancelled, vec![])),
            true,
        ),
        (
            "cancelled during, Failed after a failed wait, stop found only after the call answered",
            CallControl::default(),
            Some(in_call()),
            Some(note_failed_wait),
            vec![],
            Err(failed()),
            Err(failed()),
            true,
        ),
        (
            "cancelled during, Failed, stop recorded by a check during the call",
            CallControl::default(),
            Some(in_call()),
            Some(check),
            vec![],
            Err(failed()),
            Err(stopped(Stop::Cancelled, vec![])),
            true,
        ),
        (
            "cancelled during, a lock noted",
            CallControl::default(),
            Some(in_call()),
            None,
            vec![lock.clone()],
            Err(stopped(Stop::Cancelled, vec![])),
            Err(stopped(Stop::Cancelled, vec![lock.clone()])),
            true,
        ),
        (
            "cancelled during, an inner Stopped's own lock is not carried",
            CallControl::default(),
            Some(in_call()),
            None,
            vec![],
            Err(stopped(Stop::Cancelled, vec![lock.clone()])),
            Err(stopped(Stop::Cancelled, vec![])),
            true,
        ),
        ("not stopped, a lock noted", CallControl::default().deadline(FAR), None, None, vec![lock.clone()], Ok(7), Ok(7), true),
    ];
    for (name, control, cancel_during, after_cancel, noted, inner, expected, expect_called) in rows {
        let control = match &cancel_during {
            Some(handle) => control.cancel(handle),
            None => control,
        };
        let called = Cell::new(false);
        let answer = GitVcs::default().under(control).run(|_| {
            called.set(true);
            CallScope::note_locks_left(noted);
            if let Some(handle) = &cancel_during {
                handle.cancel();
            }
            if let Some(after_cancel) = after_cancel {
                after_cancel();
            }
            inner
        });
        assert_eq!(answer, expected, "{name}: answer");
        assert_eq!(called.get(), expect_called, "{name}: call ran");
        assert_eq!(CallScope::check(), None, "{name}: scope armed after run returned");
    }
}
