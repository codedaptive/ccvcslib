// codechi:test zut
use crate::fixed_diff_request;
use ccvcslib_data::GitEnvPolicy::Hook;
use ccvcslib_run_api::GitLimit;
use std::path::Path;

#[test]
fn fixed_diff_request_preserves_order_and_input() {
    let req = fixed_diff_request(Path::new("repo"), &["diff", "--"], Hook, &[("GIT_DIFF_OPTS", None)], Some(b"data"));
    assert_eq!(req.cwd, Path::new("repo"));
    assert_eq!(req.policy, Hook);
    assert_eq!(req.args, [
        "-c", "core.quotePath=true", "-c", "core.attributesFile=/dev/null", "-c", "diff.suppressBlankEmpty=false",
        "-c", "core.bigFileThreshold=512m", "-c", "advice.graftFileDeprecated=false",
        "-c", "diff.autoRefreshIndex=false", "diff", "--",
    ]);
    assert_eq!(req.env, [
        ("GIT_DIFF_OPTS".into(), Some("".into())), ("GIT_CONFIG_COUNT".into(), Some("0".into())),
        ("GIT_ATTR_NOSYSTEM".into(), Some("1".into())), ("GIT_NO_REPLACE_OBJECTS".into(), Some("1".into())),
        ("GIT_GRAFT_FILE".into(), Some("/dev/null".into())), ("GIT_ADVICE".into(), Some("0".into())),
        ("GIT_NO_LAZY_FETCH".into(), Some("1".into())), ("GIT_DIFF_OPTS".into(), None),
    ]);
    assert_eq!(req.stdin, Some(b"data".to_vec()));
    assert_eq!(req.limit, GitLimit::Bounded);
    assert!(req.control.is_none());
}
