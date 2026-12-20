// codechi:test zut
use crate::git_lock_request;
use ccvcslib_data::GitEnvPolicy;
use std::path::{Path, PathBuf};

#[test]
fn git_lock_request_carries_each_field_and_no_control() {
    for (index, shallow, config, config_worktree) in [(true, false, true, false), (false, true, false, true)] {
        let request =
            git_lock_request(GitEnvPolicy::Lifecycle, Path::new("/w"), index, &["refs/heads/x".into()], shallow, config, config_worktree);
        assert_eq!(request.dir, PathBuf::from("/w"));
        assert_eq!(request.policy, GitEnvPolicy::Lifecycle);
        assert_eq!(request.refs, vec!["refs/heads/x".to_owned()]);
        assert_eq!((request.index, request.shallow, request.config, request.config_worktree), (index, shallow, config, config_worktree));
        assert!(request.control.is_none());
    }
}
