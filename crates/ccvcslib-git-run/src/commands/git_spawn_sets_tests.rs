// codechi:test zit
use crate::git_spawn_sets;
use ccvcslib_data::{GitEnvPolicy, VcsError};
use std::process::Stdio;

#[test]
fn a_missing_cwd_or_file_is_not_a_working_copy() {
    let missing = std::env::temp_dir().join(format!("ccvcslib-missing-cwd-{}", std::process::id()));
    let file = std::env::current_exe().unwrap();
    assert!(!missing.try_exists().unwrap());
    assert!(file.is_file());
    #[cfg(unix)]
    let dangling = {
        let link = std::env::temp_dir().join(format!("ccvcslib-dangling-cwd-{}", std::process::id()));
        std::os::unix::fs::symlink(&missing, &link).unwrap();
        assert!(link.symlink_metadata().unwrap().file_type().is_symlink());
        assert!(!link.try_exists().unwrap());
        link
    };
    for path in [&missing, &file, #[cfg(unix)] &dangling] {
        assert!(
            matches!(
                git_spawn_sets(path, &["version"], GitEnvPolicy::Lifecycle, &[], &[], Stdio::null(), false),
                Err(VcsError::NotAWorkingCopy)
            ),
            "{path:?}"
        );
    }
    assert!(!missing.try_exists().unwrap());
    #[cfg(unix)]
    std::fs::remove_file(&dangling).unwrap();
}
