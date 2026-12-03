//! `GitVcsUnder`: a `GitVcs` whose every call runs under one `CallControl`.

use super::{CallControl, GitVcs};

/// A `GitVcs` with a deadline and a cancellation handle (`GitVcs::under`): every `Vcs` method and `GitVcs`'s own
/// methods run under `control`, and a call stopped by it answers `VcsError::Stopped`. With
/// `CallControl::default()` each call answers as `GitVcs`'s does.
#[derive(Debug, Clone)]
pub struct GitVcsUnder {
    pub(crate) vcs: GitVcs,
    pub(crate) control: CallControl,
}
