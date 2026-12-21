use crate::read_request;
use ccvcslib_run_api::{GitFiles, GitRun};
use ccvcslib_text::common_dir;
use ccvcslib_text::info_exclude_file;
use crate::{read_dot_git_entry, rule_files_reply};
use ccvcslib_data::{GitEnvPolicy, IgnoreRole, IgnoreRuleFile, VcsError};
use std::io::ErrorKind;
use std::path::Path;

pub fn git_ignore_rule_files_by_role(
    run: &impl GitRun, files: &impl GitFiles, policy: GitEnvPolicy,
    dir: &Path,
) -> Result<Vec<IgnoreRuleFile>, VcsError> {
    let excludes = exclude_entries(files, dir);
    let reply = run.reply(&read_request(dir, &["config", "--get", "core.excludesFile"], policy))?;
    match rule_files_reply(reply, files.home().as_deref()) {
        Ok(configured) => {
            let configured = configured.into_iter().map(|path| IgnoreRuleFile { path, role: IgnoreRole::ExcludesFile });
            Ok(excludes.into_iter().chain(configured).collect())
        }
        Err(error) if excludes.is_empty() => Err(error),
        Err(_) => Ok(excludes),
    }
}

fn exclude_entries(files: &impl GitFiles, dir: &Path) -> Vec<IgnoreRuleFile> {
    let Some(own) = info_exclude_file(dir, read_dot_git_entry(files, dir)) else {
        return vec![];
    };
    let git_dir = own.ancestors().nth(2).unwrap_or(dir).to_path_buf();
    match files.read_bytes(&git_dir.join("commondir")) {
        Err(error) if error.kind() == ErrorKind::NotFound => {
            vec![IgnoreRuleFile { path: own, role: IgnoreRole::RepositoryExclude }]
        }
        read => {
            let common = read.ok().and_then(|bytes| common_dir(&git_dir, &bytes));
            let repository = common.map(|common| IgnoreRuleFile {
                path: common.join("info").join("exclude"),
                role: IgnoreRole::RepositoryExclude,
            });
            std::iter::once(IgnoreRuleFile { path: own, role: IgnoreRole::WorkingCopyExclude }).chain(repository).collect()
        }
    }
}
