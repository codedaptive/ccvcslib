//! `Person`: who made a commit and when, as git reads it from the commit.

/// One author or committer line of a commit: the name, the email and the date as git's own reader splits the line
/// (what `git log --date=raw` prints for `%an`, `%ae`, `%ad`, or `%cn`, `%ce`, `%cd`), never rewritten by `.mailmap`.
/// For a line in git's own shape (`name <email> seconds +hhmm`, one space each, seconds without leading zeros, a
/// four-digit offset other than `-0000`) with no non-UTF-8 `encoding` re-encoding it, the fields are its stored
/// bytes, so passing them back to a commit write rebuilds the same id; any other line is read as git reads it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Person {
    pub name: String,
    pub email: String,
    pub date: String,
}
