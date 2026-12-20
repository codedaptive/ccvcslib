// codechi:test zit
// `true` and `libc::waitpid` are Unix-only.
#![cfg(unix)]

use crate::call_scope::CallScope;
use crate::git_group::GitGroup;
use crate::wait_until_stopped::wait_until_stopped;
use ccvcslib_data::{CallControl, VcsError, VcsFailure};
use std::process::Command;
use std::time::Duration;

fn a_failed_wait_answers_failed_with_no_exit_code() {
    let mut child = Command::new("true").spawn().unwrap();
    let mut status = 0;
    // Reap the child outside std so its subsequent wait reports ECHILD.
    assert_eq!(unsafe { libc::waitpid(child.id() as i32, &mut status, 0) }, child.id() as i32);
    let status = wait_until_stopped(&mut child, &GitGroup::new(false));
    assert!(matches!(status, Err(VcsError::Failed(VcsFailure { exit_status: None, .. }))), "{status:?}");
}

#[test]
fn a_failed_wait_answers_failed_with_no_exit_code_unarmed() {
    a_failed_wait_answers_failed_with_no_exit_code();
}

#[test]
fn a_failed_wait_answers_failed_with_no_exit_code_armed() {
    let control = CallControl::default().deadline(Duration::from_secs(3600));
    let _scope = CallScope::enter(&control);
    a_failed_wait_answers_failed_with_no_exit_code();
}
