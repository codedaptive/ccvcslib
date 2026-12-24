//! Whether a git call under a `GitEnvPolicy` removes one inherited environment variable.

use ccvcslib_data::GitEnvPolicy;

const LIFECYCLE_REMOVED: [&str; 21] = [
    "GIT_DIR",
    "GIT_WORK_TREE",
    "GIT_COMMON_DIR",
    "GIT_INDEX_FILE",
    "GIT_OBJECT_DIRECTORY",
    "GIT_ALTERNATE_OBJECT_DIRECTORIES",
    "GIT_CEILING_DIRECTORIES",
    "GIT_DISCOVERY_ACROSS_FILESYSTEM",
    "GIT_NAMESPACE",
    "GIT_CONFIG_PARAMETERS",
    "GIT_CONFIG_COUNT",
    "GIT_CONFIG",
    "GIT_PREFIX",
    "GIT_LITERAL_PATHSPECS",
    "GIT_GLOB_PATHSPECS",
    "GIT_NOGLOB_PATHSPECS",
    "GIT_ICASE_PATHSPECS",
    "GIT_SHALLOW_FILE",
    "GIT_SUPER_PREFIX",
    "GIT_GRAFT_FILE",
    "GIT_REPLACE_REF_BASE",
];

const HOOK_KEPT: [&str; 5] = [
    "GIT_EXEC_PATH",
    "GIT_AUTHOR_NAME",
    "GIT_AUTHOR_EMAIL",
    "GIT_COMMITTER_NAME",
    "GIT_COMMITTER_EMAIL",
];

pub(crate) fn git_env_removes(policy: GitEnvPolicy, name: &str) -> bool {
    match policy {
        GitEnvPolicy::Hook => {
            let upper = name.to_ascii_uppercase();
            upper.starts_with("GIT_") && !HOOK_KEPT.contains(&upper.as_str())
        }
        GitEnvPolicy::Lifecycle => {
            let name = if cfg!(windows) {
                name.to_ascii_uppercase()
            } else {
                name.to_string()
            };
            LIFECYCLE_REMOVED.contains(&name.as_str()) || is_config_pair(&name)
        }
    }
}

/// `GIT_CONFIG_KEY_<n>` or `GIT_CONFIG_VALUE_<n>`: one injected config pair (digits only after the prefix).
fn is_config_pair(name: &str) -> bool {
    let rest = name
        .strip_prefix("GIT_CONFIG_KEY_")
        .or_else(|| name.strip_prefix("GIT_CONFIG_VALUE_"));
    matches!(rest, Some(n) if !n.is_empty() && n.bytes().all(|b| b.is_ascii_digit()))
}
