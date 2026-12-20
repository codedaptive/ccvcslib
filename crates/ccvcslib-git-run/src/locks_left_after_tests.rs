// codechi:test zit
use crate::call_scope::CallScope;
use crate::locks_left_after::locks_left_after;
use crate::test_temp_dir::TempDir;
use ccvcslib_data::{CallControl, CancelHandle};
use std::fs;

#[test]
fn unit_locks_left_after_names_new_locks_of_a_stopped_run() {
    // (name, armed with a handle, stop recorded before the call, locks present before, run creates them,
    //  run cancels and checks, named)
    let rows = [
        ("absent before, created, stopped", true, false, false, true, true, true),
        ("present before, stopped", true, false, true, false, true, false),
        ("absent before, still absent, stopped", true, false, false, false, true, false),
        ("absent before, created, not stopped", true, false, false, true, false, false),
        ("unarmed, created, checked", false, false, false, true, true, false),
        ("stopped before the call, created", true, true, false, true, false, false),
    ];
    for (n, (name, armed, stopped_before, present_before, create, stop, named)) in rows.into_iter().enumerate() {
        let dir = TempDir::new(&format!("locks-left-after-{n}"));
        let (a, b) = (dir.join("index.lock"), dir.join("HEAD.lock"));
        if present_before {
            fs::write(&a, "").unwrap();
            fs::write(&b, "").unwrap();
        }
        let handle = CancelHandle::new();
        let control = if armed { CallControl::default().cancel(&handle) } else { CallControl::default() };
        let scope = CallScope::enter(&control);
        if stopped_before {
            handle.cancel();
            CallScope::check();
        }
        let answer = locks_left_after(&[a.clone(), b.clone()], || {
            if create {
                fs::write(&b, "").unwrap();
                fs::write(&a, "").unwrap();
            }
            if stop {
                handle.cancel();
                CallScope::check();
            }
            7
        });
        assert_eq!(answer, 7, "{name}: run's answer");
        let expected = if named { vec![a.clone(), b.clone()] } else { vec![] };
        assert_eq!(scope.locks_left(), expected, "{name}: named");
        let exists = present_before || create;
        assert_eq!((a.exists(), b.exists()), (exists, exists), "{name}: files left as they were");
    }
}
