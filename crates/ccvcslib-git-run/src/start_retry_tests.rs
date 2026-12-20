// codechi:test zut
#[cfg(unix)]
use crate::call_scope::CallScope;
use crate::start_retry::start_retry;
use ccvcslib_data::VcsError;
#[cfg(unix)]
use ccvcslib_data::{CallControl, CancelHandle, Stop};
use std::io;
use std::path::Path;
use std::time::Duration;

const ARGS: [&str; 2] = ["ls-remote", "https://u:p@h/x"];

/// A row's name, spawn script, tries, sleeps (ms), OS error (None: a start) and the end of the failure's message.
type Row = (&'static str, Vec<Option<i32>>, usize, Vec<u128>, Option<i32>, &'static str);

/// Runs `start_retry` with a spawn answering `script` in order (an OS error number, or None for a start) and a
/// sleeper that records each sleep, calling `on_sleep` first: the answer, the tries made and the sleeps in ms.
fn run_script(script: &[Option<i32>], mut on_sleep: impl FnMut()) -> (Result<(), VcsError>, usize, Vec<u128>) {
    let (mut tries, mut sleeps) = (0, Vec::new());
    let answer = start_retry(
        Path::new("/usr/bin/git"),
        Path::new("/w"),
        &ARGS,
        || {
            tries += 1;
            script[tries - 1].map_or(Ok(()), |code| Err(io::Error::from_raw_os_error(code)))
        },
        |step: Duration| {
            on_sleep();
            sleeps.push(step.as_millis());
        },
    );
    (answer, tries, sleeps)
}

/// Every step of a wait is 50 ms: 100 ms is two steps, 400 ms eight.
#[test]
fn only_eagain_emfile_and_enfile_are_tried_again_after_100_then_400_ms() {
    #[cfg(unix)]
    let full = vec![50, 50, 50, 50, 50, 50, 50, 50, 50, 50];
    let rows: Vec<Row> = vec![
        #[cfg(unix)]
        ("EAGAIN always", vec![Some(libc::EAGAIN); 3], 3, full.clone(), Some(libc::EAGAIN), " (tried 3 times)"),
        #[cfg(unix)]
        (
            "EMFILE always",
            vec![Some(libc::EMFILE); 3],
            3,
            full.clone(),
            Some(libc::EMFILE),
            "Too many open files (os error 24) (tried 3 times)",
        ),
        #[cfg(unix)]
        ("ENFILE always", vec![Some(libc::ENFILE); 3], 3, full, Some(libc::ENFILE), " (tried 3 times)"),
        #[cfg(unix)]
        ("EMFILE then a start", vec![Some(libc::EMFILE), None], 2, vec![50, 50], None, ""),
        #[cfg(unix)]
        (
            "EMFILE then EACCES",
            vec![Some(libc::EMFILE), Some(libc::EACCES)],
            2,
            vec![50, 50],
            Some(libc::EACCES),
            "(os error 13) (tried 2 times)",
        ),
        #[cfg(unix)]
        ("EACCES", vec![Some(libc::EACCES)], 1, vec![], Some(libc::EACCES), "(os error 13)"),
        #[cfg(unix)]
        ("ENOENT", vec![Some(libc::ENOENT)], 1, vec![], Some(libc::ENOENT), "(os error 2)"),
        #[cfg(unix)]
        ("EPERM", vec![Some(libc::EPERM)], 1, vec![], Some(libc::EPERM), "(os error 1)"),
        #[cfg(windows)]
        ("Windows code 4", vec![Some(4)], 1, vec![], Some(4), "(os error 4)"),
    ];
    for (name, script, tries, sleeps, os_error, end) in rows {
        let (answer, made, slept) = run_script(&script, || {});
        assert_eq!((made, slept), (tries, sleeps), "{name}");
        let Some(code) = os_error else {
            assert_eq!(answer, Ok(()), "{name}");
            continue;
        };
        let Err(VcsError::Failed(failure)) = answer else { panic!("{name}: not Failed: {answer:?}") };
        assert!(failure.message.starts_with("git could not be started: /usr/bin/git in /w: "), "{name}");
        assert!(failure.message.ends_with(end), "{name}: {}", failure.message);
        assert_eq!(failure.os_error, Some(code), "{name}");
        assert_eq!(failure.args, vec!["ls-remote", "https://***@h/x"], "{name}");
        assert_eq!((failure.exit_status, failure.signal), (None, None), "{name}");
    }
}

/// Each row: whether the handle is cancelled before the call (else by the first sleep), and the tries and sleeps
/// expected before the stop is answered.
#[cfg(unix)]
#[test]
fn a_stopped_call_makes_no_further_try_and_answers_stopped() {
    let rows = [("cancelled before", true, 0, vec![]), ("cancelled in the wait", false, 1, vec![50])];
    for (name, before, tries, sleeps) in rows {
        let handle = CancelHandle::new();
        if before {
            handle.cancel();
        }
        let _scope = CallScope::enter(&CallControl::default().cancel(&handle));
        let (answer, made, slept) = run_script(&[Some(libc::EMFILE); 3], || handle.cancel());
        assert_eq!(answer, Err(VcsError::Stopped { stop: Stop::Cancelled, locks_left: Vec::new() }), "{name}");
        assert_eq!((made, slept), (tries, sleeps), "{name}");
    }
}
