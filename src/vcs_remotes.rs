//! `VcsRemotes`: the questions of `Vcs` that read and write a remote (docs/spec/SPEC-wuji-questions.md section 12),
//! declared with `Vcs`'s own signatures and a blanket impl over every `Vcs`, each method calling `Vcs`'s.
//! Every method defaults to Unavailable, so a type implementing `VcsRemotes` directly writes only the methods it
//! answers; each doc is `Vcs`'s own, and its "keeps this default, Unavailable" names this default as well as
//! `Vcs`'s. The blanket impl overrides every method with `Vcs`'s, so a `Vcs`'s answers are never bypassed.

use super::{Vcs, RefValue, VcsError, OperationLabel, FetchOutcome, PushOutcome, PushReport, RefPush};
use std::path::Path;

// Each method's doc opens with its question's number ("6. ..."), which markdown reads as a list item and the lint
// then wants the doc's later lines indented under it; the number is the method's question, not a list.
#[allow(clippy::doc_lazy_continuation)]
pub trait VcsRemotes {
    /// 49. The refs the remote `remote` has that match `patterns` (every ref, `HEAD` included, for none), in the
    /// system's order, each name as the system prints it, an annotated tag's own id unpeeled (no peeled lines). An
    /// unknown remote is the system's own failure, Failed with its exit code (git: 128); a remote name that is empty,
    /// starts with `-` or holds a NUL, and a pattern starting with `-`, are Failed before anything runs. A network
    /// call: runs with no time limit. A system that cannot answer keeps this default, Unavailable.
    fn remote_refs(&self, _dir: &Path, _remote: &str, _patterns: &[String]) -> Result<Vec<RefValue>, VcsError> {
        Err(VcsError::Unavailable)
    }

    /// 49. The URLs the system would push the configured remote `remote` to, as it resolves them; a remote with no
    /// url answers its own name, so a configured remote never answers an empty list. A remote that is not configured
    /// is Failed with code 2; a remote name that is empty, starts with `-` or holds a NUL is Failed before anything
    /// runs. A system that cannot answer keeps this default, Unavailable.
    fn remote_push_urls(&self, _dir: &Path, _remote: &str) -> Result<Vec<String>, VcsError> {
        Err(VcsError::Unavailable)
    }

    /// 68. Sets the full ref `local_ref` to the id the remote `remote` has for its full ref `remote_ref`, forced,
    /// writing no other ref: Fetched, or MissingSource when the remote has no such ref, with `local_ref` untouched.
    /// An unknown remote, and a fetch into the branch checked out in a working copy, are the system's own refusal,
    /// Failed with its exit code. A remote name that is empty, starts with `-` or holds a NUL is Failed("not a usable
    /// remote name"), a ref not starting with `refs/` Failed("not a full ref name"), and a ref holding a NUL, a line
    /// break, `:`, `*` or `^` Failed, all before anything runs. A network call: runs with no time limit. A system
    /// that cannot answer keeps this default, Unavailable.
    fn fetch_ref(
        &self,
        _dir: &Path,
        _remote: &str,
        _remote_ref: &str,
        _local_ref: &str,
    ) -> Result<FetchOutcome, VcsError> {
        Err(VcsError::Unavailable)
    }

    /// 69. Sets or deletes each ref of `pushes` on the remote `remote` in one push, each only if it passes its check,
    /// and answers one outcome per push, in order: Pushed, UpToDate, or Refused with why. Given a configured
    /// remote's name, the system also moves or deletes the local remote-tracking ref the remote's fetch refspec maps a
    /// pushed ref to; given a URL or a path, nothing is promised about tracking refs. A push the system refuses before
    /// sending anything (a local pre-push hook) is Failed with its message and exit code. No pushes
    /// is an empty answer without checking or running anything, whatever the remote and the label. A remote name that
    /// is empty, starts with `-` or holds a NUL is Failed("not a usable remote name"), a ref not starting with `refs/`
    /// Failed("not a full ref name"), an id not 40 or 64 hex digits Failed("not a revision id"), a ref holding a NUL,
    /// a line break, `:`, `*` or `^`, or given twice, is Failed, and a delete not under At is Failed("a
    /// delete needs At: <ref>"), all before anything runs. The system's own hooks run; `label`, when
    /// given, is set on the run for them to read, and one that is not allowed is Failed("label not allowed") before
    /// anything runs, when there is a push to run. A network call: runs with no time limit. A system that cannot
    /// answer keeps this default, Unavailable.
    fn push_refs(
        &self,
        _dir: &Path,
        _remote: &str,
        _pushes: &[RefPush],
        _label: Option<&OperationLabel>,
    ) -> Result<Vec<PushOutcome>, VcsError> {
        Err(VcsError::Unavailable)
    }

    /// 69a. As 69, but all or none: one push that either sets or deletes every ref of `pushes` on the remote
    /// `remote`, or changes none of them, and answers one outcome per push, in order: Pushed, UpToDate, or Refused
    /// with why. When any push is refused, the remote keeps every ref as it was, and each push the system did not
    /// refuse for its own reason is Refused(Other("atomic push failed")); a push whose ref already holds the pushed id
    /// is UpToDate, as the system prints it. A remote that cannot push all or none is
    /// Failed with its message and exit code, and nothing is pushed ref by ref. Given a configured remote's name, the
    /// system also moves or deletes the local remote-tracking ref the remote's fetch refspec maps a pushed ref to;
    /// given a URL or a path, nothing is promised about tracking refs. A push the system refuses before
    /// sending anything (a local pre-push hook) is Failed with its message and exit code. No pushes is an empty answer
    /// without checking or running anything, whatever the remote and the label. The same checks as 69 come before
    /// anything runs: a remote name that is empty, starts with `-` or holds a NUL is Failed("not a usable remote
    /// name"), a ref not starting with `refs/` Failed("not a full ref name"), an id not 40 or 64 hex digits
    /// Failed("not a revision id"), a ref holding a NUL, a line break, `:`, `*` or `^`, or given twice, is Failed, and
    /// a delete not under At is Failed("a delete needs At: <ref>"). The system's own hooks run; `label`, when given, is
    /// set on the run for them to read (`None` sets nothing and removes nothing), and one that is not allowed is
    /// Failed("label not allowed") before anything runs, when there is a push to run. A network call: runs with no
    /// time limit. A system that cannot answer keeps this default, Unavailable.
    fn push_refs_atomic(
        &self,
        _dir: &Path,
        _remote: &str,
        _pushes: &[RefPush],
        _label: Option<&OperationLabel>,
    ) -> Result<Vec<PushOutcome>, VcsError> {
        Err(VcsError::Unavailable)
    }

    /// 69b. As 69, answering the outcomes with the remote's messages in order.
    /// A system that cannot answer keeps this default, Unavailable.
    fn push_refs_with_messages(
        &self,
        _dir: &Path,
        _remote: &str,
        _pushes: &[RefPush],
        _label: Option<&OperationLabel>,
    ) -> Result<PushReport, VcsError> {
        Err(VcsError::Unavailable)
    }

    /// 69c. As 69a, answering the outcomes with the remote's messages in order.
    /// A system that cannot answer keeps this default, Unavailable.
    fn push_refs_atomic_with_messages(
        &self,
        _dir: &Path,
        _remote: &str,
        _pushes: &[RefPush],
        _label: Option<&OperationLabel>,
    ) -> Result<PushReport, VcsError> {
        Err(VcsError::Unavailable)
    }
}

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
