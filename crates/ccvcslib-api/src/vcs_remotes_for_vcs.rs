use ccvcslib_data::{FetchOutcome, OperationLabel, PushOutcome, PushReport, RefPush, RefValue, VcsError};
use super::{Vcs, VcsRemotes};
use std::path::Path;

impl<T: Vcs + ?Sized> VcsRemotes for T {
    fn remote_refs(&self, dir: &Path, remote: &str, patterns: &[String]) -> Result<Vec<RefValue>, VcsError> {
        Vcs::remote_refs(self, dir, remote, patterns)
    }
    fn remote_push_urls(&self, dir: &Path, remote: &str) -> Result<Vec<String>, VcsError> {
        Vcs::remote_push_urls(self, dir, remote)
    }
    fn fetch_ref(
        &self,
        dir: &Path,
        remote: &str,
        remote_ref: &str,
        local_ref: &str,
    ) -> Result<FetchOutcome, VcsError> {
        Vcs::fetch_ref(self, dir, remote, remote_ref, local_ref)
    }
    fn push_refs(
        &self,
        dir: &Path,
        remote: &str,
        pushes: &[RefPush],
        label: Option<&OperationLabel>,
    ) -> Result<Vec<PushOutcome>, VcsError> {
        Vcs::push_refs(self, dir, remote, pushes, label)
    }
    fn push_refs_atomic(
        &self,
        dir: &Path,
        remote: &str,
        pushes: &[RefPush],
        label: Option<&OperationLabel>,
    ) -> Result<Vec<PushOutcome>, VcsError> {
        Vcs::push_refs_atomic(self, dir, remote, pushes, label)
    }
    fn push_refs_with_messages(
        &self,
        dir: &Path,
        remote: &str,
        pushes: &[RefPush],
        label: Option<&OperationLabel>,
    ) -> Result<PushReport, VcsError> {
        Vcs::push_refs_with_messages(self, dir, remote, pushes, label)
    }
    fn push_refs_atomic_with_messages(
        &self,
        dir: &Path,
        remote: &str,
        pushes: &[RefPush],
        label: Option<&OperationLabel>,
    ) -> Result<PushReport, VcsError> {
        Vcs::push_refs_atomic_with_messages(self, dir, remote, pushes, label)
    }
}
