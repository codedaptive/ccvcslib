//! `person_env`: the three per-run variables that give a commit write one person's identity, or leave it to git.

use ccvcslib_data::{Person, VcsError};

/// The env entries for one role of a commit write; `names` is that role's name, email and date variables, in that
/// order (`GIT_AUTHOR_*` or `GIT_COMMITTER_*`). For `Some(person)` they are set to its name, email and date as given;
/// for None all three are removed, so git takes its configured identity and the current date and no value the caller
/// inherited reaches the run (git ranks these variables above `user.*`, `author.*` and `committer.*` config).
/// Failed with no exit status, before git runs, when the name or email holds `<`, `>`, a line break or NUL (they
/// would end or split the ident in the commit header), or the date holds a line break or NUL (it goes into git's
/// environment and the header as given). An empty name or email is left to git, which refuses it with its own exit.
pub(crate) fn person_env<'a>(
    names: [&'static str; 3],
    person: Option<&'a Person>,
) -> Result<[(&'static str, Option<&'a str>); 3], VcsError> {
    let Some(person) = person else {
        return Ok([(names[0], None), (names[1], None), (names[2], None)]);
    };
    let checks: [(&str, &[char]); 3] = [
        (&person.name, &['<', '>', '\n', '\r', '\0']),
        (&person.email, &['<', '>', '\n', '\r', '\0']),
        (&person.date, &['\n', '\r', '\0']),
    ];
    for ((value, refused), name) in checks.into_iter().zip(names) {
        if value.contains(refused) {
            return Err(VcsError::Failed(format!("{name} holds a character git cannot record: {value:?}").into()));
        }
    }
    Ok([(names[0], Some(&person.name)), (names[1], Some(&person.email)), (names[2], Some(&person.date))])
}
