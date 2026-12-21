// codechi:test zut
use crate::git_spawn_sets;
use ccvcslib_data::{GitEnvPolicy, VcsError};
use std::process::Stdio;

#[test]
fn a_missing_cwd_or_file_is_not_a_working_copy() {
    let missing = std::env::temp_dir().join(format!("ccvcslib-missing-cwd-{}", std::process::id()));
    let file = std::env::current_exe().unwrap();
    assert!(!missing.try_exists().unwrap());
    assert!(file.is_file());
    for path in [&missing, &file] {
        assert!(
            matches!(
                git_spawn_sets(path, &["version"], GitEnvPolicy::Lifecycle, &[], &[], Stdio::null(), false),
                Err(VcsError::NotAWorkingCopy)
            ),
            "{path:?}"
        );
    }
    assert!(!missing.try_exists().unwrap());
}
