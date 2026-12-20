//! `VcsFailure`'s `Display`: its message, and the signal that ended git when one did.

use super::VcsFailure;
use std::fmt;

/// Writes the message; when a signal is set, then `git <args joined by a space> was stopped by signal <n>`, after
/// `; ` when the message is not empty. The exit status is for callers that read it, not part of the text.
impl fmt::Display for VcsFailure {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.message)?;
        let Some(signal) = self.signal else { return Ok(()) };
        if !self.message.is_empty() {
            f.write_str("; ")?;
        }
        write!(f, "git {} was stopped by signal {signal}", self.args.join(" "))
    }
}
