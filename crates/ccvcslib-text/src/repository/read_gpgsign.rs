//! `read_gpgsign`: the `commit.gpgsign` value `git config -z --type=bool --get` prints (section 27).

use ccvcslib_data::VcsError;

/// Reads the output of `git config -z --type=bool --get commit.gpgsign` on exit 0: exactly one NUL-ended record,
/// `true` or `false`. Anything else is Failed naming the record as read: git with `--type=bool` and `--get` never
/// prints one.
pub fn read_gpgsign(out: &[u8]) -> Result<bool, VcsError> {
    match out {
        b"true\0" => Ok(true),
        b"false\0" => Ok(false),
        _ => {
            let record = String::from_utf8_lossy(out);
            Err(VcsError::Failed(format!("commit.gpgsign record not readable: {record:?}").into()))
        }
    }
}
