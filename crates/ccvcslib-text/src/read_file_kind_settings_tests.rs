// codechi:test zut
use crate::read_file_kind_settings::read_file_kind_settings;
use ccvcslib_data::{FileKindSettings, VcsError, VcsFailure};

#[test]
fn reads_last_record_per_key_with_git_defaults() {
    // Git for Windows defaults core.symlinks to false; every other git to true.
    let symlinks_default = !cfg!(windows);
    let ok = |file_mode, symlinks| Ok(FileKindSettings { file_mode, symlinks });
    let rows: [(&str, &[u8], Result<FileKindSettings, VcsError>); 8] = [
        ("empty: both defaults", b"", ok(true, symlinks_default)),
        ("filemode false only", b"core.filemode\nfalse\0", ok(false, symlinks_default)),
        ("symlinks false only", b"core.symlinks\nfalse\0", ok(true, false)),
        ("both", b"core.filemode\nfalse\0core.symlinks\ntrue\0", ok(false, true)),
        ("last wins: true then false", b"core.filemode\ntrue\0core.filemode\nfalse\0", ok(false, symlinks_default)),
        ("last wins: false then true", b"core.symlinks\nfalse\0core.symlinks\ntrue\0", ok(true, true)),
        (
            "unknown key",
            b"core.bare\nfalse\0",
            Err(VcsError::Failed(VcsFailure::from("not a file kind setting: \"core.bare\\nfalse\""))),
        ),
        (
            "not a boolean",
            b"core.filemode\nmaybe\0",
            Err(VcsError::Failed(VcsFailure::from("not a file kind setting: \"core.filemode\\nmaybe\""))),
        ),
    ];
    for (label, stdout, expected) in rows {
        assert_eq!(read_file_kind_settings(stdout), expected, "{label}");
    }
}
