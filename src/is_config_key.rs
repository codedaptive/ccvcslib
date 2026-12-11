//! `is_config_key`: whether a key may be given to `git config --get` as question 92's key.

/// False for a key git would read as an option (it starts with `-`) or that holds a NUL, LF or CR, which section 28
/// refuses before git runs (a NUL cannot be passed as an argument at all); every other key is given to git, which
/// judges its syntax itself.
pub(crate) fn is_config_key(key: &str) -> bool {
    !key.starts_with('-') && !key.contains(['\0', '\n', '\r'])
}
