//! `IndexRecord`: one record of `git ls-files -s -z` output.

/// One `<mode> SP <object> SP <stage> TAB <path>` record as `parse_index_records` reads it: its three header fields as
/// text and its path as the bytes git printed.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct IndexRecord {
    /// The mode git records for the path (`100644`, `100755`, `120000`, `160000`).
    pub mode: String,
    /// The id of the object the entry holds.
    pub object: String,
    /// The merge stage, one digit: `0` for a merged entry.
    pub stage: String,
    /// The path, unquoted (`-z`), as git printed it.
    pub path: Vec<u8>,
}
