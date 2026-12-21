// codechi:test zut
use crate::read_request;
use ccvcslib_data::GitEnvPolicy::{Hook, Lifecycle};
use ccvcslib_run_api::GitLimit;
use std::path::Path;

#[test]
fn prefixes_read_config_and_sets_stored_object_and_read_environment() {
    for (policy, args, expected) in [
        (Lifecycle, &["diff", "HEAD"][..], &["-c", "diff.autoRefreshIndex=false", "diff", "HEAD"][..]),
        (Hook, &["status"][..], &["-c", "diff.autoRefreshIndex=false", "status"][..]),
    ] {
        let request = read_request(Path::new("repo"), args, policy);
        assert_eq!(request.cwd, Path::new("repo"));
        assert_eq!(request.args, expected);
        assert_eq!(request.policy, policy);
        assert_eq!(request.env, [
            ("GIT_NO_REPLACE_OBJECTS".into(), Some("1".into())),
            ("GIT_GRAFT_FILE".into(), Some("/dev/null".into())),
            ("GIT_ADVICE".into(), Some("0".into())),
            ("GIT_NO_LAZY_FETCH".into(), Some("1".into())),
        ]);
        assert_eq!(request.stdin, None);
        assert_eq!(request.limit, GitLimit::Bounded);
        assert!(request.control.is_none());
    }
}
