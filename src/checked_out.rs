//! `CheckedOut`: what a working copy has checked out, read at one moment.

use super::Revision;

/// The branch a working copy's HEAD names, as a full ref (`refs/heads/main`; None when detached), and the commit it
/// stands on (None when the branch has no commit yet). Both come from one read, so they stood together.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CheckedOut {
    pub branch: Option<String>,
    pub revision: Option<Revision>,
}
