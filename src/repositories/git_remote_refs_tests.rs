// codechi:test zut
use crate::{GitVcs, Vcs, VcsError};
use std::path::Path;

#[test]
fn remote_refs_refuses_an_unusable_remote_or_a_dash_led_pattern_before_git_runs() {
    let rows: Vec<(&str, Vec<String>, &str)> = vec![
        ("-oops", Vec::new(), "not a usable remote name"),
        ("origin", vec!["--upload-pack=x".to_string()], "not a usable ref pattern"),
        ("origin", vec!["main".to_string(), "-h".to_string()], "not a usable ref pattern"),
    ];
    for (remote, patterns, message) in rows {
        assert_eq!(
            GitVcs::default().remote_refs(Path::new("/nonexistent"), remote, &patterns),
            Err(VcsError::Failed(message.into())),
            "{remote:?} {patterns:?}"
        );
    }
}
