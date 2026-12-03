//! `OperationLabel`: one environment variable a write sets on the git it starts.

/// The variable `name=value` set on the git run of a write that takes a label (questions 52, 53, 69 and 69a), so the
/// hooks git runs during it can read which operation started it. The name is the caller's; `is_allowed_label` says
/// which names and values the crate sets, and anything else is refused before git runs.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct OperationLabel {
    pub name: String,
    pub value: String,
}
