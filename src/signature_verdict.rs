//! `SignatureVerdict`: what git says of a commit's signature, as `Vcs::commit_signature` answers it.
//!
//! No sibling unit tests: it is plain data with no logic; what it carries is tested through `commit_signature` in
//! `tests/vcs/git_vcs_commit_signature.rs`, and its reading from git's letter in `src/parse_commit_signature_tests.rs`.

/// The verdict of question 78, one per letter git prints for `%G?`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum SignatureVerdict {
    /// `G`: a good signature by a key the repository's settings trust.
    Good,
    /// `B`: a bad signature; the commit's bytes do not match it.
    Bad,
    /// `U`: a good signature by a key of unknown validity (for ssh, one the allowed-signers file does not name).
    GoodUnknownValidity,
    /// `X`: a good signature that has expired.
    GoodExpiredSignature,
    /// `Y`: a good signature by a key that has expired.
    GoodExpiredKey,
    /// `R`: a good signature by a key that has been revoked.
    GoodRevokedKey,
    /// `E`, or `N` for a commit that holds a signature header: the signature could not be checked; git's stderr, as
    /// git wrote it.
    CannotCheck(String),
    /// `N` for a commit that holds no signature header.
    Unsigned,
}
