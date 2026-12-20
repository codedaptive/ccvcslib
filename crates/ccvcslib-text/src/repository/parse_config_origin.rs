//! `parse_config_origin`: the one record `git config --show-scope --show-origin -z --get` prints.

use ccvcslib_data::{ConfigScope, ConfigSetting, VcsError};
use std::path::PathBuf;

/// Reads `<scope> NUL file:<origin> NUL <value> NUL`: the scope one of `system`, `global`, `local` and `worktree`,
/// the origin returned as git printed it (a relative path stays relative), the value as written. Anything else
/// (not exactly three NUL-ended fields, an origin without `file:`, another scope, a field that is not UTF-8) is
/// Failed naming the record.
pub fn parse_config_origin(stdout: &[u8]) -> Result<ConfigSetting, VcsError> {
    read_record(stdout).ok_or_else(|| {
        let record = String::from_utf8_lossy(stdout);
        VcsError::Failed(format!("not a config record: {record:?}").into())
    })
}

fn read_record(stdout: &[u8]) -> Option<ConfigSetting> {
    let fields: Vec<&str> = std::str::from_utf8(stdout.strip_suffix(b"\0")?).ok()?.split('\0').collect();
    let [scope, origin, value] = fields.as_slice() else { return None };
    let scope = match *scope {
        "system" => ConfigScope::System,
        "global" => ConfigScope::Global,
        "local" => ConfigScope::Local,
        "worktree" => ConfigScope::Worktree,
        _ => return None,
    };
    Some(ConfigSetting { value: value.to_string(), scope, origin: PathBuf::from(origin.strip_prefix("file:")?) })
}
