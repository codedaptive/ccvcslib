//! `VcsError`'s `Display`: one line per error.

use super::{Stop, VcsError};
use std::fmt;

impl fmt::Display for VcsError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            VcsError::NotAWorkingCopy => f.write_str("not a working copy"),
            VcsError::Unavailable => f.write_str("version control unavailable"),
            VcsError::Failed(failure) => failure.fmt(f),
            VcsError::Stopped { stop, locks_left } => {
                f.write_str(match stop {
                    Stop::DeadlinePassed => "stopped: deadline passed",
                    Stop::Cancelled => "stopped: cancelled",
                })?;
                for (index, lock) in locks_left.iter().enumerate() {
                    f.write_str(if index == 0 { "; lock files left: " } else { ", " })?;
                    write!(f, "{}", lock.display())?;
                }
                Ok(())
            }
        }
    }
}
