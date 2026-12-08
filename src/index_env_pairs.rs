//! `index_env_pairs`: the env pairs that point a git run at an index file of its own and keep that index whole.
//! Its callers are `TempIndex::env` and `git_fill_through_own_index`.

/// The pairs a run puts in its env list to read and write the index file at `index`: `GIT_INDEX_FILE` set to
/// `index`, and `core.splitIndex=false` given as environment config (`GIT_CONFIG_COUNT`/`KEY_0`/`VALUE_0`), which
/// makes git write the index whole, dropping any split copied from a real index, so no shared base is written into
/// the git dir. The policy removes inherited `GIT_CONFIG_COUNT`/`KEY_<n>`/`VALUE_<n>`, so these do not collide.
pub(crate) fn index_env_pairs(index: &str) -> [(&'static str, Option<&str>); 4] {
    [
        ("GIT_INDEX_FILE", Some(index)),
        ("GIT_CONFIG_COUNT", Some("1")),
        ("GIT_CONFIG_KEY_0", Some("core.splitIndex")),
        ("GIT_CONFIG_VALUE_0", Some("false")),
    ]
}
