//! `is_allowed_label`: whether the crate may set an operation label on a git run.

use ccvcslib_data::OperationLabel;

/// Names that change how a shell, the loader or a program finds its code, so a label never sets them.
const DENIED_NAMES: [&str; 10] = [
    "PATH",
    "HOME",
    "IFS",
    "SHELL",
    "ENV",
    "BASH_ENV",
    "LD_PRELOAD",
    "LD_LIBRARY_PATH",
    "DYLD_INSERT_LIBRARIES",
    "DYLD_LIBRARY_PATH",
];

/// Prefixes no label name may start with: git's own variables, the crate's, and the loaders'.
const DENIED_PREFIXES: [&str; 4] = ["GIT_", "CCVCSLIB_", "LD_", "DYLD_"];

/// Spec question 73: `name` is 1 to 64 characters of `A-Z`, `0-9` and `_`, starting with a letter, starts with none of
/// `DENIED_PREFIXES` and is none of `DENIED_NAMES`; `value` holds no NUL, line feed or carriage return (it may be
/// empty).
pub(crate) fn is_allowed_label(label: &OperationLabel) -> bool {
    let name = label.name.as_str();
    (1..=64).contains(&name.len())
        && name.starts_with(|c: char| c.is_ascii_uppercase())
        && name.bytes().all(|c| c.is_ascii_uppercase() || c.is_ascii_digit() || c == b'_')
        && !DENIED_PREFIXES.iter().any(|prefix| name.starts_with(prefix))
        && !DENIED_NAMES.contains(&name)
        && !label.value.contains(['\0', '\n', '\r'])
}
