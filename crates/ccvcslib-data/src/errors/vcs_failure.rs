//! `VcsFailure`: what `VcsError::Failed` carries.

/// Why git gave no answer, in words, git's exit code when the failure is git exiting non-zero with a code, the
/// arguments git ran with, the signal that ended git when one did, and the OS error number when git could not be
/// started.
#[derive(Debug, Clone, PartialEq, Eq)]
#[non_exhaustive]
pub struct VcsFailure {
    /// Why there is no answer: git's own words when git said why, else the crate's, each URL's user part shown as
    /// `***` as in `args`, with the same exception for a password holding '://'.
    pub message: String,
    /// Git's exit code when git exited non-zero with one; None when the failure is not an exit (an answer that
    /// cannot be used, a request the crate refuses) or a signal ended git.
    pub exit_status: Option<i32>,
    /// The arguments git ran with after the program name, in order, as the crate passed them, its own `-c` settings
    /// included. A URL's user part `scheme://user[:password]@` is shown as `scheme://***@`; a password holding '://'
    /// is masked only after its last '://'. Empty where no git ran (a request refused before any run) or for an answer
    /// the crate could not use from a run it does not name, except a start that failed, which carries the arguments
    /// it tried. Never an environment value or input given to git on stdin.
    pub args: Vec<String>,
    /// On macOS and Linux, the signal that ended git when one did and the crate did not send it. Always None on
    /// Windows, where a killed git has an exit code, kept in `exit_status`.
    pub signal: Option<i32>,
    /// The OS error number when git could not be started (`errno` on every system but Windows, the system error
    /// code on Windows); None in every other failure.
    pub os_error: Option<i32>,
}
