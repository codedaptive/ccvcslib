// codechi:test zut
use crate::parse_config_origin::parse_config_origin;
use ccvcslib_data::{ConfigScope, ConfigSetting, VcsError, VcsFailure};
use std::path::PathBuf;

#[test]
fn parses_config_records() {
    let rows: &[(&str, &[u8], Result<ConfigSetting, VcsError>)] = &[
        ("system", b"system\0file:/etc/gitconfig\0system value\0", Ok(ConfigSetting { value: "system value".into(), scope: ConfigScope::System, origin: PathBuf::from("/etc/gitconfig") })),
        ("global", b"global\0file:/home/user/config\0global value\0", Ok(ConfigSetting { value: "global value".into(), scope: ConfigScope::Global, origin: PathBuf::from("/home/user/config") })),
        ("local relative", b"local\0file:.git/config\0local value\0", Ok(ConfigSetting { value: "local value".into(), scope: ConfigScope::Local, origin: PathBuf::from(".git/config") })),
        ("worktree", b"worktree\0file:config.worktree\0worktree value\0", Ok(ConfigSetting { value: "worktree value".into(), scope: ConfigScope::Worktree, origin: PathBuf::from("config.worktree") })),
        ("empty value", b"local\0file:config\0\0", Ok(ConfigSetting { value: "".into(), scope: ConfigScope::Local, origin: PathBuf::from("config") })),
        ("line break", b"local\0file:config\0x\ny\0", Ok(ConfigSetting { value: "x\ny".into(), scope: ConfigScope::Local, origin: PathBuf::from("config") })),
        ("too few fields", b"local\0file:config\0", Err(VcsError::Failed(VcsFailure::from("not a config record: \"local\\0file:config\\0\"")))),
        ("too many fields", b"local\0file:config\0x\0extra\0", Err(VcsError::Failed(VcsFailure::from("not a config record: \"local\\0file:config\\0x\\0extra\\0\"")))),
        ("missing terminator", b"local\0file:config\0x", Err(VcsError::Failed(VcsFailure::from("not a config record: \"local\\0file:config\\0x\"")))),
        ("non-file origin", b"local\0command line:\0x\0", Err(VcsError::Failed(VcsFailure::from("not a config record: \"local\\0command line:\\0x\\0\"")))),
        ("unknown scope", b"command\0file:config\0x\0", Err(VcsError::Failed(VcsFailure::from("not a config record: \"command\\0file:config\\0x\\0\"")))),
        ("invalid origin utf8", b"local\0file:\xff\0x\0", Err(VcsError::Failed(VcsFailure::from("not a config record: \"local\\0file:�\\0x\\0\"")))),
        ("invalid value utf8", b"local\0file:config\0\xff\0", Err(VcsError::Failed(VcsFailure::from("not a config record: \"local\\0file:config\\0�\\0\"")))),
    ];
    for (label, stdout, expected) in rows {
        assert_eq!(&parse_config_origin(stdout), expected, "{label}");
    }
}
