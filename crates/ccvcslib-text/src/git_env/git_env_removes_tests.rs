// codechi:test zut
use crate::git_env_removes;
use ccvcslib_data::GitEnvPolicy;

#[test]
fn lifecycle_removes_repository_history_shallow_config_prefix_and_pathspec_redirects() {
    for name in [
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
        "GIT_CONFIG_KEY_0",
        "GIT_CONFIG_VALUE_12",
        "GIT_PREFIX",
        "GIT_LITERAL_PATHSPECS",
        "GIT_GLOB_PATHSPECS",
        "GIT_NOGLOB_PATHSPECS",
        "GIT_ICASE_PATHSPECS",
        "GIT_SHALLOW_FILE",
        "GIT_SUPER_PREFIX",
        "GIT_GRAFT_FILE",
        "GIT_REPLACE_REF_BASE",
    ] {
        assert!(git_env_removes(GitEnvPolicy::Lifecycle, name), "{name}");
    }
}

#[cfg(windows)]
#[test]
fn lifecycle_removes_history_and_shallow_redirects_without_case() {
    for name in ["git_shallow_file", "Git_Super_Prefix", "git_graft_file", "Git_Replace_Ref_Base"] {
        assert!(git_env_removes(GitEnvPolicy::Lifecycle, name), "{name}");
    }
}

#[cfg(not(windows))]
#[test]
fn lifecycle_keeps_history_and_shallow_redirects_in_another_case() {
    for name in ["git_graft_file", "Git_Shallow_File", "git_super_prefix", "Git_Replace_Ref_Base"] {
        assert!(!git_env_removes(GitEnvPolicy::Lifecycle, name), "{name}");
    }
}

#[test]
fn lifecycle_keeps_the_users_own_config_files_and_unrelated_variables() {
    for name in [
        "GIT_CONFIG_GLOBAL",
        "GIT_CONFIG_SYSTEM",
        "GIT_CONFIG_NOSYSTEM",
        "GIT_EXEC_PATH",
        "GIT_AUTHOR_NAME",
        "GIT_CONFIG_KEY_",
        "GIT_CONFIG_KEY_x",
        "HOME",
        "PATH",
    ] {
        assert!(!git_env_removes(GitEnvPolicy::Lifecycle, name), "{name}");
    }
}

#[test]
fn hook_keeps_the_exec_path_and_the_callers_identity() {
    for name in [
        "GIT_DIR",
        "GIT_CEILING_DIRECTORIES",
        "GIT_CONFIG_GLOBAL",
        "GIT_AUTHOR_DATE",
        "GIT_COMMITTER_DATE",
        "git_committer_date",
        "git_dir",
        "Git_Config_Count",
        "GIT_PREFIX",
        "GIT_GLOB_PATHSPECS",
        "GIT_NOGLOB_PATHSPECS",
        "GIT_ICASE_PATHSPECS",
    ] {
        assert!(git_env_removes(GitEnvPolicy::Hook, name), "{name}");
    }
    for name in [
        "GIT_EXEC_PATH", "git_exec_path", "GIT_AUTHOR_NAME", "GIT_AUTHOR_EMAIL",
        "GIT_COMMITTER_NAME", "GIT_COMMITTER_EMAIL", "git_author_name", "git_author_email",
        "Git_Committer_Name", "git_committer_email", "HOME", "PATH", "XGIT_DIR",
    ] {
        assert!(!git_env_removes(GitEnvPolicy::Hook, name), "{name}");
    }
}
