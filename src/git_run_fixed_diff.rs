//! `git_run_fixed_diff`: a bounded git run with the settings that shape diff text fixed, for `change_identity` and
//! `series_comparison`.
//!
//! No sibling unit tests: it runs git, which a unit test may not; its ZITs are `change_identity` and
//! `series_comparison` in `tests/vcs/git_vcs_commit_reads.rs`.

use super::git_env_stored::GIT_ENV_STORED;
use super::git_limit::GitLimit;
use super::git_read_config::GIT_READ_CONFIG;
use super::git_read_env::GIT_READ_ENV;
use super::git_reply::GitReply;
use super::git_run_with_input::git_run_with_input;
use super::GitEnvPolicy;
use std::path::Path;

/// Config given by `-c`, which git applies after every config file, so the user's and the repository's settings for
/// these keys do not reach the text: paths quoted the same way, no attributes file of the user's, blank context
/// lines kept as written, the binary size threshold at git's default (a user's lower value ignored), no graft-file
/// advice on stderr. Diff runs are reads, so `GIT_READ_CONFIG` (`-c diff.autoRefreshIndex=false`) comes after them.
const FIXED_CONFIG: [&str; 10] = [
    "-c",
    "core.quotePath=true",
    "-c",
    "core.attributesFile=/dev/null",
    "-c",
    "diff.suppressBlankEmpty=false",
    "-c",
    "core.bigFileThreshold=512m",
    "-c",
    "advice.graftFileDeprecated=false",
];

/// Variables set for the run besides `GIT_ENV_STORED` and `GIT_READ_ENV`: no `GIT_DIFF_OPTS` context or format, no
/// injected config pairs, no system attributes file.
const FIXED_ENV: [(&str, Option<&str>); 3] =
    [("GIT_DIFF_OPTS", Some("")), ("GIT_CONFIG_COUNT", Some("0")), ("GIT_ATTR_NOSYSTEM", Some("1"))];

/// `git <FIXED_CONFIG> <GIT_READ_CONFIG> <args>` in `cwd` through `git_run_with_input`, bounded, with `FIXED_ENV`
/// applied, then `GIT_ENV_STORED`, then `GIT_READ_ENV`, then this run's own `env`, so a caller can add a variable
/// (`GIT_ATTR_SOURCE`) or override one of them. `input` is written to stdin when given; stdin is closed otherwise.
pub(crate) fn git_run_fixed_diff(
    cwd: &Path,
    args: &[&str],
    policy: GitEnvPolicy,
    env: &[(&str, Option<&str>)],
    input: Option<&[u8]>,
) -> GitReply {
    git_run_with_input(
        cwd,
        &[FIXED_CONFIG.as_slice(), GIT_READ_CONFIG.as_slice(), args].concat(),
        policy,
        &[FIXED_ENV.as_slice(), GIT_ENV_STORED.as_slice(), &GIT_READ_ENV, env].concat(),
        input,
        GitLimit::Bounded,
    )
}
