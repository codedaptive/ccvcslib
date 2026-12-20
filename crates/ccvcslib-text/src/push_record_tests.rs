// codechi:test zut
use super::push_record::push_record;
use ccvcslib_data::{PushOutcome, PushRefusal};

#[test]
fn push_record_reads_porcelain_lines() {
    let refused = |reason: PushRefusal| Some(PushOutcome::Refused(reason));
    let rows = [
        ("*\t1111111111111111111111111111111111111111:refs/heads/new\t[new branch]", "refs/heads/new", Some(PushOutcome::Pushed)),
        (" \trefs/heads/main:refs/heads/main\t1111111..2222222", "refs/heads/main", Some(PushOutcome::Pushed)),
        ("+\trefs/heads/main:refs/heads/main\t2222222...1111111 (forced update)", "refs/heads/main", Some(PushOutcome::Pushed)),
        ("-\t:refs/heads/gone\t[deleted]", "refs/heads/gone", Some(PushOutcome::Pushed)),
        ("=\trefs/heads/x:refs/heads/x\t[up to date]", "refs/heads/x", Some(PushOutcome::UpToDate)),
        ("!\trefs/heads/x:refs/heads/x\t[rejected] (stale info)", "refs/heads/x", refused(PushRefusal::Stale)),
        ("!\trefs/heads/x:refs/heads/x\t[rejected] (non-fast-forward)", "refs/heads/x", refused(PushRefusal::NotFastForward)),
        ("!\trefs/heads/x:refs/heads/x\t[rejected] (fetch first)", "refs/heads/x", refused(PushRefusal::NotFastForward)),
        (
            "!\trefs/heads/x:refs/heads/x\t[remote rejected] (pre-receive hook declined)",
            "refs/heads/x",
            refused(PushRefusal::HookDeclined),
        ),
        ("!\trefs/heads/x:refs/heads/x\t[remote rejected] (hook declined)", "refs/heads/x", refused(PushRefusal::HookDeclined)),
        (
            "!\trefs/heads/x:refs/heads/x\t[remote rejected] (shallow update not allowed)",
            "refs/heads/x",
            refused(PushRefusal::Other("[remote rejected] (shallow update not allowed)".into())),
        ),
        (
            "!\t1111111111111111111111111111111111111111:refs/heads/y\t[rejected] (atomic push failed)",
            "refs/heads/y",
            refused(PushRefusal::Other("atomic push failed".into())),
        ),
    ];
    for (line, to, outcome) in rows {
        assert_eq!(push_record(line), outcome.map(|outcome| (to, outcome)), "{line:?}");
    }
    for line in ["To /tmp/remote.git", "Done", "", "?\trefs/heads/x:refs/heads/x\t[odd]"] {
        assert_eq!(push_record(line), None, "{line:?}");
    }
}
