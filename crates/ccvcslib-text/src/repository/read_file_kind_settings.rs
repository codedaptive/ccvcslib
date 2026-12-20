//! `read_file_kind_settings`: the file kind settings `git config -z --type=bool --get-regexp` prints.

use ccvcslib_data::{FileKindSettings, VcsError};

/// Reads the output of `git config -z --type=bool --get-regexp ^core\.(filemode|symlinks)$`: NUL-ended records
/// `<lower-case key> LF <true|false>`. Where a key appears more than once, the last record decides. A key with no
/// record gets git's default: `file_mode` true; `symlinks` true, except false on Windows, as Git for Windows
/// defaults; so empty output is both defaults. A record that is not one of the two keys with `true` or `false` is
/// Failed naming the record: git with `--type=bool` and this anchored pattern never prints one.
pub fn read_file_kind_settings(stdout: &[u8]) -> Result<FileKindSettings, VcsError> {
    let mut settings = FileKindSettings { file_mode: true, symlinks: !cfg!(windows) };
    let records = stdout.strip_suffix(b"\0").unwrap_or(stdout);
    for record in records.split(|byte| *byte == 0).filter(|_| !stdout.is_empty()) {
        match record {
            b"core.filemode\ntrue" => settings.file_mode = true,
            b"core.filemode\nfalse" => settings.file_mode = false,
            b"core.symlinks\ntrue" => settings.symlinks = true,
            b"core.symlinks\nfalse" => settings.symlinks = false,
            _ => {
                let record = String::from_utf8_lossy(record);
                return Err(VcsError::Failed(format!("not a file kind setting: {record:?}").into()));
            }
        }
    }
    Ok(settings)
}
