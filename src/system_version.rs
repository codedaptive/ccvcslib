//! `SystemVersion`: the version the system reports, and whether it meets the write floor.
//!
//! No sibling unit tests: it is plain data with no logic; what it carries is tested through `system_version` in
//! `tests/vcs/git_vcs_process_cap.rs`.

/// The answer of question 71, `system_version`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SystemVersion {
    /// The version as the system reports it (`2.46.0`), vendor suffixes kept (`2.39.5 (Apple Git-154)`,
    /// `2.46.0.windows.1`).
    pub found: String,
    /// Whether `found` is at least the write floor, 2.46.0, compared on its major, minor and patch numbers with
    /// vendor suffixes ignored. A caller with a lower floor of its own compares `found` itself.
    pub meets_write_floor: bool,
}
