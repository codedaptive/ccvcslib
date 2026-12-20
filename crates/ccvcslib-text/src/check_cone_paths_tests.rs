// codechi:test zut
use super::check_cone_paths::check_cone_paths;
use ccvcslib_data::VcsError;

#[test]
fn check_cone_paths_refuses_the_first_unusable_path() {
    let refused = |named: &str| Err(VcsError::Failed(named.into()));
    let rows: [(&[&str], Result<(), VcsError>); 7] = [
        (&["d", ""], refused(r#"not a usable path: """#)),
        (&["d", "a\nb"], refused(r#"not a usable path: "a\nb""#)),
        (&["a\rb"], refused(r#"not a usable path: "a\rb""#)),
        (&["a\0b"], refused(r#"not a usable path: "a\0b""#)),
        (&["-d"], refused(r#"not a usable path: "-d""#)),
        (&["d", "-e", ""], refused(r#"not a usable path: "-e""#)),
        (&["d", "e/f", "a-b"], Ok(())),
    ];
    for (paths, answer) in rows {
        let paths: Vec<String> = paths.iter().map(|path| path.to_string()).collect();
        assert_eq!(check_cone_paths(&paths), answer, "{paths:?}");
    }
}
