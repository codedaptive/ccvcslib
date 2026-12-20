//! `start_retry`: starts git, trying again when the system refuses the start for want of processes or open files.

use super::call_scope::CallScope;
use ccvcslib_text::masked_args;
use ccvcslib_data::{VcsError, VcsFailure};
use std::ffi::OsStr;
use std::io;
use std::path::Path;
use std::time::Duration;

/// The waits before the second and the third try: each refusal clears as other processes end or close files.
const START_WAITS: [Duration; 2] = [Duration::from_millis(100), Duration::from_millis(400)];

/// The longest sleep between two stop checks while waiting, so a stopped call is noticed at least every 50 ms.
const STEP: Duration = Duration::from_millis(50);

/// The started git from `spawn`. A start refused for want of processes or open files (`retryable`) is tried again
/// after each of `START_WAITS`, slept through `sleep` in steps of at most `STEP`; the caller holds git's slot
/// throughout. The armed call (`CallScope::check`) is checked before each try and after each step: once stopped, no
/// further try is made and the answer is `Stopped`, with no locks left (the call's own runner names them). Any other
/// error, or the third refusal, is `Failed` (`start_failed`).
pub(crate) fn start_retry<T, S: AsRef<OsStr>>(
    program: &Path,
    dir: &Path,
    args: &[S],
    mut spawn: impl FnMut() -> io::Result<T>,
    mut sleep: impl FnMut(Duration),
) -> Result<T, VcsError> {
    let mut waits = START_WAITS.iter();
    let mut tries = 0;
    loop {
        stop_check()?;
        tries += 1;
        let error = match spawn() {
            Ok(started) => return Ok(started),
            Err(error) => error,
        };
        match waits.next() {
            Some(&wait) if retryable(&error) => wait_in_steps(wait, &mut sleep)?,
            _ => return Err(start_failed(program, dir, args, &error, tries)),
        }
    }
}

/// `Stopped` when the armed call is stopped, else nothing.
fn stop_check() -> Result<(), VcsError> {
    CallScope::check().map_or(Ok(()), |stop| Err(VcsError::Stopped { stop, locks_left: Vec::new() }))
}

/// Sleeps `wait` in steps of at most `STEP`, checking for a stop after each.
fn wait_in_steps(wait: Duration, sleep: &mut impl FnMut(Duration)) -> Result<(), VcsError> {
    let mut left = wait;
    while !left.is_zero() {
        let step = left.min(STEP);
        sleep(step);
        stop_check()?;
        left -= step;
    }
    Ok(())
}

/// On every system but Windows, a start refused with `EAGAIN` (the process limit, or no memory to fork), `EMFILE`
/// (this process's open-file limit) or `ENFILE` (the system's).
#[cfg(unix)]
fn retryable(error: &io::Error) -> bool {
    matches!(error.raw_os_error(), Some(libc::EAGAIN | libc::EMFILE | libc::ENFILE))
}

/// Windows retries no start error.
#[cfg(not(unix))]
fn retryable(_error: &io::Error) -> bool {
    false
}

/// `Failed` with `git could not be started: <program> in <dir>: <error>`, ` (tried <n> times)` added when more than
/// one try was made, the masked `args` and the error's OS number; no exit status and no signal.
fn start_failed<S: AsRef<OsStr>>(program: &Path, dir: &Path, args: &[S], error: &io::Error, tries: u32) -> VcsError {
    let tried = if tries > 1 { format!(" (tried {tries} times)") } else { String::new() };
    let message = format!("git could not be started: {} in {}: {error}{tried}", program.display(), dir.display());
    VcsError::Failed({
        let mut value = VcsFailure::new(message, None);
        value.args = masked_args(args);
        value.os_error = error.raw_os_error();
        value
    })
}
