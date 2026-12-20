//! `exclude_pathspec`: the git pathspec that leaves one `Exclude` out of `add`, or its refusal.
//! Its unit tests are in exclude_pathspec_tests.rs.

use ccvcslib_data::{Exclude, VcsError};

/// The `:(exclude,glob)` pathspec for `exclude`, for an `add` run without `GIT_LITERAL_PATHSPECS` (that variable
/// turns pathspec magic off, so each exclude carries its own). Under `glob` magic `*`, `?`, `[` and `\` are pattern
/// characters, so each is written as a one-character bracket class (`[*]`, `[?]`, `[[]`, `[\\]`) that matches only
/// itself; outside a bracket class no `\` is an escape, and a `\` is written as the class `[\\]`. Every other
/// character, `/` and `]` included, is as it is. `Folder(s)` is `**/<s>/**`: the folder at the top and at any depth,
/// with everything under it, and never a file of that name. In `Path(s)` the first character that is not `!`, `^` or
/// `/` is bracketed as well, once (`[c]`, `[]]` for a `]`): with no literal name left before it (a leading `!`, `^`
/// and `/` stay as written), git matches the pattern against the whole path only, never as a leading folder, so it
/// leaves out that path and nothing under a folder of that name. `!` and `^` are never bracketed, since
/// `[!` and `[^` open a negated class, and git's `[/]` never matches a separator, so a path of only those three is
/// written as it is (checked on git 2.56, docs/spec/SPEC-wuji-questions.md question 57).
///
/// Refused before git runs, Failed("not a usable exclude: ...") with no exit status: an empty exclude, one with an
/// empty, `.` or `..` part, a leading or trailing `/`, or a NUL (git cannot be given it); and on Windows one holding a
/// `\`, since Git for Windows reads every `\` in a pathspec as a folder separator. A leading `-` is taken as it is:
/// the pathspec goes after `--` and starts with `:`, so git never reads it as an option.
pub fn exclude_pathspec(exclude: &Exclude) -> Result<String, VcsError> {
    let (Exclude::Folder(path) | Exclude::Path(path)) = exclude;
    let unusable = path.contains('\0')
        || (cfg!(windows) && path.contains('\\'))
        || path.split('/').any(|part| matches!(part, "" | "." | ".."));
    if unusable {
        return Err(VcsError::Failed(format!("not a usable exclude: {path:?}").into()));
    }
    let pattern = match exclude {
        Exclude::Folder(_) => format!("**/{}/**", escaped(path)),
        Exclude::Path(_) => match path.char_indices().find(|&(_, c)| !matches!(c, '!' | '^' | '/')) {
            Some((at, first)) => {
                format!("{}{}{}", &path[..at], bracketed(first), escaped(&path[at + first.len_utf8()..]))
            }
            None => path.clone(),
        },
    };
    Ok(format!(":(exclude,glob){pattern}"))
}

/// `path` with each `*`, `?`, `[` and `\` bracketed.
fn escaped(path: &str) -> String {
    path.chars()
        .map(|c| if matches!(c, '*' | '?' | '[' | '\\') { bracketed(c) } else { c.to_string() })
        .collect()
}

/// `c` as a one-character bracket class: `[c]`, and `[\\]` for a `\`, which glob reads as an escape inside a class.
fn bracketed(c: char) -> String {
    if c == '\\' { r"[\\]".to_string() } else { format!("[{c}]") }
}
