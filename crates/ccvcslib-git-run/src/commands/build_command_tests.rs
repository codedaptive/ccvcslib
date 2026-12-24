// codechi:test zut
use super::build_command::build_command;
use ccvcslib_data::GitEnvPolicy;
use std::ffi::OsStr;
use std::path::Path;
use std::process::Stdio;

#[test]
fn per_call_env_cannot_remove_or_enable_terminal_prompts() {
    for prompt in [None, Some("1")] {
        let command = build_command(
            "/no/git", Path::new("/"), &["status"], GitEnvPolicy::Lifecycle,
            &[("GIT_TERMINAL_PROMPT", "0")],
            &[("GIT_TERMINAL_PROMPT", prompt), ("X_NEON", Some("y"))],
            Stdio::null(),
        );
        let value = |key: &str| command.get_envs().find(|(name, _)| *name == key).and_then(|(_, v)| v);
        assert_eq!(value("GIT_TERMINAL_PROMPT"), Some(OsStr::new("0")), "{prompt:?}");
        assert_eq!(value("X_NEON"), Some(OsStr::new("y")), "{prompt:?}");
    }
}
