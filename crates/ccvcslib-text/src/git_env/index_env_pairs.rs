pub fn index_env_pairs(index: &str) -> [(&'static str, Option<&str>); 4] {
    [
        ("GIT_INDEX_FILE", Some(index)),
        ("GIT_CONFIG_COUNT", Some("1")),
        ("GIT_CONFIG_KEY_0", Some("core.splitIndex")),
        ("GIT_CONFIG_VALUE_0", Some("false")),
    ]
}
