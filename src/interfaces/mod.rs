#[cfg(test)]
mod vcs_tests;
#[cfg(test)]
mod vcs_hooks_tests;
#[cfg(test)]
mod vcs_reads_tests;
#[cfg(test)]
mod vcs_remotes_tests;
#[cfg(test)]
mod vcs_working_copies_tests;
#[cfg(test)]
mod vcs_writes_tests;
#[cfg(test)]
#[path = "wait_bounded_tests.rs"]
mod wait_bounded_integration;
#[cfg(all(test, unix))]
#[path = "ref_writes_unlimited_tests.rs"]
mod ref_writes_unlimited_integration;
