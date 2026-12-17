// codechi:test zut
use crate::user_home::user_home;
use std::ffi::OsString;
use std::path::PathBuf;

/// One case: its name, `HOME`, `USERPROFILE`, and the folder expected.
type Row = (&'static str, Option<&'static str>, Option<&'static str>, Option<&'static str>);

#[test]
fn user_home_takes_home_then_userprofile_on_windows() {
    let rows: Vec<Row> = vec![
        ("HOME only", Some("/home/ann"), None, Some("/home/ann")),
        ("both", Some("/home/ann"), Some("C:\\Users\\ann"), Some("/home/ann")),
        ("an empty HOME", Some(""), Some("C:\\Users\\ann"), Some("")),
        ("neither", None, None, None),
        // USERPROFILE is read on Windows only; elsewhere it is ignored.
        ("USERPROFILE only", None, Some("C:\\Users\\ann"), if cfg!(windows) { Some("C:\\Users\\ann") } else { None }),
    ];
    for (case, home, userprofile, expected) in rows {
        assert_eq!(
            user_home(home.map(OsString::from), userprofile.map(OsString::from)),
            expected.map(PathBuf::from),
            "{case}"
        );
    }
}
