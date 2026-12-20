use crate::CallScope;
use ccvcslib_data::{CallControl, VcsError};

pub fn run_under<T>(control: &CallControl, call: impl FnOnce() -> Result<T, VcsError>) -> Result<T, VcsError> {
    let scope = CallScope::enter(control);
    if let Some(stop) = CallScope::check() {
        return Err(VcsError::Stopped { stop, locks_left: Vec::new() });
    }
    let answer = call();
    let during = CallScope::stopped();
    let failed_wait = CallScope::failed_wait();
    let after = CallScope::check();
    match (during, after, answer) {
        (None, _, failed @ Err(VcsError::Failed(_))) if failed_wait => failed,
        (Some(stop), _, _) | (None, Some(stop), _) => Err(VcsError::Stopped { stop, locks_left: scope.locks_left() }),
        (None, None, answer) => answer,
    }
}
