//! `VcsError` as a standard error.

use crate::VcsError;

impl std::error::Error for VcsError {}
