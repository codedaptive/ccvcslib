use super::PushOutcome;

/// The outcomes and remote messages from one push.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PushReport {
    /// One outcome per requested ref, in request order.
    pub outcomes: Vec<PushOutcome>,
    /// Lines sent by the remote, in order, with URL user parts masked.
    pub remote_messages: Vec<String>,
}
