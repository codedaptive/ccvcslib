mod git_env_removed;
mod git_env_removes;
mod git_env_sets;
mod git_env_stored;
mod git_read_config;
mod git_read_env;
mod git_no_hooks;
mod git_person_vars;
mod user_home;
mod is_allowed_label;
mod label_env;
mod person_env;
mod index_env_pairs;
#[cfg(test)]
mod user_home_tests;
#[cfg(test)]
mod git_env_removes_tests;
#[cfg(test)]
mod git_env_sets_tests;
#[cfg(test)]
mod git_env_removed_tests;
#[cfg(test)]
mod is_allowed_label_tests;
#[cfg(test)]
mod label_env_tests;
#[cfg(test)]
mod person_env_tests;
#[cfg(test)]
mod index_env_pairs_tests;

pub(crate) use git_env_removes::git_env_removes;
pub(crate) use git_person_vars::GIT_PERSON_VARS;
pub(crate) use is_allowed_label::is_allowed_label;
pub(crate) use person_env::person_env;

pub use git_env_removed::git_env_removed;
pub use git_env_sets::git_env_sets;
pub use git_env_stored::GIT_ENV_STORED;
pub use git_no_hooks::GIT_NO_HOOKS;
pub use git_read_config::GIT_READ_CONFIG;
pub use git_read_env::GIT_READ_ENV;
pub use index_env_pairs::index_env_pairs;
pub use label_env::label_env;
pub use user_home::user_home;
