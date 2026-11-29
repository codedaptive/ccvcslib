//! `PushRefusal`: why the remote, or git before sending, refused one `RefPush`.

/// The reason one push of a `push_refs` call was refused; the remote ref is unchanged.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum PushRefusal {
    /// The remote ref was not at the value the push's check expected (`MustNotExist` or `At`).
    Stale,
    /// The push would not move the remote ref forward, and its check is `FastForwardOnly`.
    NotFastForward,
    /// A hook on the remote declined it.
    HookDeclined,
    /// Any other refusal, carrying the system's summary verbatim.
    Other(String),
}
