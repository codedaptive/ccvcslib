use ccvcslib_data::GitEnvPolicy;
use ccvcslib_run_api::{GitLimit, GitRequest};
use std::path::Path;

pub(super) fn check_request(case: &str, req: &GitRequest, args: &[&str], limit: GitLimit, extra: Option<(&str, &str)>) {
    assert_eq!(req.cwd, Path::new("repo"), "{case}");
    assert_eq!(req.policy, GitEnvPolicy::Lifecycle, "{case}");
    assert_eq!(req.args, args, "{case}");
    assert_eq!(req.limit, limit, "{case}");
    assert!(req.stdin.is_none() && req.control.is_none(), "{case}");
    let mut env = vec![
        ("GIT_NO_REPLACE_OBJECTS".into(), Some("1".into())),
        ("GIT_GRAFT_FILE".into(), Some("/dev/null".into())),
        ("GIT_ADVICE".into(), Some("0".into())),
    ];
    if let Some((key, value)) = extra {
        env.push((key.into(), Some(value.into())));
    }
    assert_eq!(req.env, env, "{case}");
}
