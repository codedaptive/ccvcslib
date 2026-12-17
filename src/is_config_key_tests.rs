// codechi:test zut
use crate::is_config_key::is_config_key;

#[test]
fn identifies_config_keys_safe_to_pass_to_git() {
    for (label, key, expected) in [
        ("ordinary", "core.hooksPath", true),
        ("git decides syntax", "nodot", true),
        ("empty", "", true),
        ("dash first", "--global", false),
        ("dash later", "core.some-key", true),
        ("nul", "core.\0key", false),
        ("newline", "core.\nkey", false),
        ("carriage return", "core.\rkey", false),
    ] {
        assert_eq!(is_config_key(key), expected, "{label}");
    }
}
