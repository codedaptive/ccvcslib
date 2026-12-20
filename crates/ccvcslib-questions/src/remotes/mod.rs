mod git_remote_push_urls;
mod git_remote_refs;
mod classify_fetch_ref;
mod git_fetch_ref;
mod read_push_records;
mod git_push_refs;
mod git_pack_store;
#[cfg(test)]
mod classify_fetch_ref_tests;
#[cfg(test)]
mod git_fetch_ref_tests;
#[cfg(test)]
mod read_push_records_tests;
#[cfg(test)]
mod git_push_refs_tests;
pub use git_fetch_ref::git_fetch_ref;
pub use git_pack_store::git_pack_store;
pub use git_push_refs::git_push_refs;
pub use git_remote_push_urls::git_remote_push_urls;
pub use git_remote_refs::git_remote_refs;
pub(crate) use classify_fetch_ref::classify_fetch_ref;
pub(crate) use read_push_records::read_push_records;

#[cfg(test)]
mod git_remote_refs_tests;
#[cfg(test)]
mod git_remote_push_urls_tests;

use ccvcslib_data::GitEnvPolicy;
use ccvcslib_run_api::{GitLimit, GitRequest};
use ccvcslib_text::GIT_ENV_STORED;
use std::ffi::OsString;
use std::path::Path;

fn request(
    policy: GitEnvPolicy,
    dir: &Path,
    args: impl IntoIterator<Item = impl Into<OsString>>,
    extra: &[(&str, Option<&str>)],
    limit: GitLimit,
) -> GitRequest {
    GitRequest {
        cwd: dir.to_path_buf(),
        args: args.into_iter().map(Into::into).collect(),
        policy,
        env: GIT_ENV_STORED.iter().chain(extra)
            .map(|&(key, value)| (key.to_owned(), value.map(str::to_owned))).collect(),
        stdin: None,
        limit,
        control: None,
    }
}

#[cfg(test)]
fn check_request(case: &str, req: &GitRequest, args: &[&str], limit: GitLimit, extra: Option<(&str, &str)>) {
    assert_eq!(req.cwd, Path::new("repo"), "{case}");
    assert_eq!(req.policy, GitEnvPolicy::Lifecycle, "{case}");
    assert_eq!(req.args, args, "{case}");
    assert_eq!(req.limit, limit, "{case}");
    assert!(req.stdin.is_none() && req.control.is_none(), "{case}");
    let mut env = vec![
        ("GIT_NO_REPLACE_OBJECTS".into(), Some("1".into())),
        ("GIT_GRAFT_FILE".into(), Some("/dev/null".into())),
        ("GIT_ADVICE".into(), Some("0".into())),
    ];
    if let Some((key, value)) = extra {
        env.push((key.into(), Some(value.into())));
    }
    assert_eq!(req.env, env, "{case}");
}
