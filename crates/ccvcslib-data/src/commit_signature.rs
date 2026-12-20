//! `CommitSignature`: a commit's signature verdict, signer and key, as `Vcs::commit_signature` answers them.
//!
//! No sibling unit tests: it is plain data with no logic; what it carries is tested through `commit_signature` in
//! `tests/vcs/git_vcs_commit_signature.rs`.

use super::SignatureVerdict;

/// The answer of question 78, `commit_signature`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CommitSignature {
    /// What git says of the signature (`%G?`).
    pub verdict: SignatureVerdict,
    /// The signer git names (`%GS`; for ssh, the allowed-signers principal); None when git prints nothing.
    pub signer: Option<String>,
    /// The key git names (`%GK`; for ssh, its `SHA256:` fingerprint); None when git prints nothing.
    pub key: Option<String>,
}
