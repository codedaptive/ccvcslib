//! `FetchOutcome`: what a `fetch_ref` did.

/// Either the local ref now holds the remote ref's id, or the remote has no such ref.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum FetchOutcome {
    /// The local ref was set to the remote ref's id, forced.
    Fetched,
    /// The remote has no such ref; the local ref is untouched.
    MissingSource,
}
