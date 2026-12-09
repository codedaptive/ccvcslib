//! `HeadTarget`: what a working copy's HEAD file names, as `read_head_target` reads it.
//!
//! No sibling unit tests: it is plain data with no logic; what it carries is tested through `read_head_target` in
//! src/read_head_target_tests.rs.

/// The target of a HEAD file's first line.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum HeadTarget<'a> {
    /// `ref:`, any run of spaces, tabs, CRs and LFs (none included) and a full ref name: the ref HEAD names.
    Ref(&'a str),
    /// A full object id: HEAD is detached.
    Detached,
}
