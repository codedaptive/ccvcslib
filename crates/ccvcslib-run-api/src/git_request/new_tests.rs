// codechi:test zut
use super::GitRequest;
use crate::GitLimit;
use ccvcslib_data::GitEnvPolicy;
use std::ffi::OsString;
use std::path::{Path, PathBuf};

#[test]
fn new_carries_each_field_and_no_control() {
    let request = GitRequest::new(
        Path::new("/w"),
        &["-c", "a=b", "status"],
        GitEnvPolicy::Lifecycle,
        &[("GIT_X", Some("1")), ("GIT_Y", None)],
        Some(b"in".as_slice()),
        GitLimit::Unlimited,
    );
    assert_eq!(request.cwd, PathBuf::from("/w"));
    assert_eq!(request.args, vec![OsString::from("-c"), OsString::from("a=b"), OsString::from("status")]);
    assert_eq!(request.policy, GitEnvPolicy::Lifecycle);
    assert_eq!(request.env, vec![("GIT_X".to_owned(), Some("1".to_owned())), ("GIT_Y".to_owned(), None)]);
    assert_eq!(request.stdin, Some(b"in".to_vec()));
    assert_eq!(request.limit, GitLimit::Unlimited);
    assert!(request.control.is_none());
}
