//! `Listing`: which listing question 51 (`listing_size`) counts the characters of.

use super::Revision;

/// A listing git would print for a person, each run with no pager, colour off and no external diff driver.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Listing {
    /// `log -p base..tip`: the commits `tip` reaches and `base` does not, each with its patch, limited to `paths`.
    LogWithPatches { base: Revision, tip: Revision, paths: Vec<String> },
    /// The patch between the revisions `from` and `to`, limited to `paths`.
    Diff { from: Revision, to: Revision, paths: Vec<String> },
    /// The patch from the checked-out revision to the working copy's files, staged and unstaged together (`diff
    /// HEAD`), limited to `paths`.
    DiffToWorkingCopy { paths: Vec<String> },
    /// The working copy's status in the long form a person reads (`status --long`).
    Status,
}
