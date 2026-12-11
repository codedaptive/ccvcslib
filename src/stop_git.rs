//! `stop_git`: how a git call's wait stops a git a wait gives up on or cannot read, as an armed or an unarmed call.
//!
//! No sibling unit tests: it stops a real process, which a unit test may not start; its ZITs are
//! `stop_failed_wait_integration`'s in `src/stop_failed_wait_tests.rs` and `wait_bounded_integration`'s in
//! `src/wait_bounded_tests.rs`.

use super::call_scope::CallScope;
use super::git_group::GitGroup;
use super::git_stop::git_stop;
use std::process::Child;

/// Stops `child`, a git started in `group`, and waits for it. An armed call (`CallScope::armed`), and the signing run
/// whatever the call (`GitGroup::session`, section 27 step 6: a signer left running would keep its prompt open or its
/// key busy), stops it with `git_stop`: its group when it has one (the process group it leads on macOS and Linux, its
/// job object on Windows), else git alone. Any other unarmed run kills git and waits for it, either result ignored.
pub(crate) fn stop_git(child: &mut Child, group: &GitGroup) {
    if CallScope::armed() || group.session {
        git_stop(child, group);
    } else {
        let _ = child.kill();
        let _ = child.wait();
    }
}
