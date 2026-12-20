// codechi:test zut
use super::is_allowed_label::is_allowed_label;
use ccvcslib_data::OperationLabel;

#[test]
fn is_allowed_label_keeps_spec_73() {
    let long_ok = format!("A{}", "B".repeat(63));
    let long_bad = format!("A{}", "B".repeat(64));
    for (name, value, allowed) in [
        ("MORTAR_OP", "land-42", true),
        ("MORTAR_OP", "", true),
        ("A", "x", true),
        ("X1_2", "x", true),
        (long_ok.as_str(), "x", true),
        (long_bad.as_str(), "x", false),
        ("", "x", false),
        ("1ABC", "x", false),
        ("_ABC", "x", false),
        ("lowercase", "x", false),
        ("MORTAR-OP", "x", false),
        ("MORTAR OP", "x", false),
        ("ÄBC", "x", false),
        ("GIT_FOO", "x", false),
        ("GIT_", "x", false),
        ("CCVCSLIB_X", "x", false),
        ("PATH", "x", false),
        ("HOME", "x", false),
        ("IFS", "x", false),
        ("SHELL", "x", false),
        ("ENV", "x", false),
        ("BASH_ENV", "x", false),
        ("LD_PRELOAD", "x", false),
        ("LD_LIBRARY_PATH", "x", false),
        ("DYLD_INSERT_LIBRARIES", "x", false),
        ("DYLD_LIBRARY_PATH", "x", false),
        ("LD_X", "x", false),
        ("DYLD_X", "x", false),
        ("PATHS", "x", true),
        ("MORTAR_OP", "a\0b", false),
        ("MORTAR_OP", "a\nb", false),
        ("MORTAR_OP", "a\rb", false),
    ] {
        let label = OperationLabel { name: name.into(), value: value.into() };
        assert_eq!(is_allowed_label(&label), allowed, "{name:?} = {value:?}");
    }
}
