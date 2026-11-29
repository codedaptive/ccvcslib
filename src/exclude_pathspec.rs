//! `exclude_pathspec`: the git pathspec that leaves one `Exclude` out of `add`, or its refusal.
//! Its unit tests are in exclude_pathspec_tests.rs.

use super::{Exclude, VcsError};

/// The `:(exclude,glob)` pathspec for `exclude`, for an `add` run without `GIT_LITERAL_PATHSPECS` (that variable
/// turns pathspec magic off, so each exclude carries its own). Under `glob` magic `*`, `?`, `[` and `\` are pattern
/// characters, so each is escaped with a `\` and matches only itself. `Folder(s)` is `**/<s>/**`: the folder at the
/// top and at any depth, with everything under it, and never a file of that name. `Path(s)` has its first character
/// escaped as well, once: with no literal prefix left, git matches the pattern against the whole path only, never
/// as a leading folder, so it leaves out that path and nothing under a folder of that name (checked on git 2.56,
/// docs/spec/SPEC-wuji-questions.md question 57).
///
/// Refused before git runs, Failed("not a usable exclude: ...") with no exit status: an empty exclude, one with an
/// empty, `.` or `..` part, a leading or trailing `/`, or a NUL (git cannot be given it). A leading `-` is taken as it
/// is: the pathspec goes after `--` and starts with `:`, so git never reads it as an option.
pub(crate) fn exclude_pathspec(exclude: &Exclude) -> Result<String, VcsError> {
    let (Exclude::Folder(path) | Exclude::Path(path)) = exclude;
    let unusable = path.contains('\0') || path.split('/').any(|part| matches!(part, "" | "." | ".."));
    if unusable {
        return Err(VcsError::Failed(format!("not a usable exclude: {path:?}").into()));
    }
    Ok(match exclude {
        Exclude::Folder(_) => format!(":(exclude,glob)**/{}/**", escaped(path)),
        Exclude::Path(_) if path.starts_with(['\\', '*', '?', '[']) => format!(":(exclude,glob){}", escaped(path)),
        Exclude::Path(_) => format!(":(exclude,glob)\\{}", escaped(path)),
    })
}

/// `path` with a `\` before each `\`, `*`, `?` and `[`.
fn escaped(path: &str) -> String {
    path.chars().fold(String::new(), |mut out, c| {
        if matches!(c, '\\' | '*' | '?' | '[') {
            out.push('\\');
        }
        out.push(c);
        out
    })
}
