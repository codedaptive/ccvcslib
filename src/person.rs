//! `Person`: who made a commit and when, as the commit stores it.

/// One author or committer line of a commit: the name, the email and the date, each exactly as stored (the date
/// raw, `<seconds> <offset>`), never rewritten by `.mailmap`, so passing them back to a commit write rebuilds the
/// same id.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Person {
    pub name: String,
    pub email: String,
    pub date: String,
}
