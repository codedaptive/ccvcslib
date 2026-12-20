//! `listed_blob_ids`: the blob ids `git ls-tree -r -z` lists, for question 63's prefetch.

use super::ls_tree_record_bytes::ls_tree_record_bytes;
use ccvcslib_data::VcsError;

/// The id of each record of `stdout` (NUL-ended `ls-tree -z` records, read by `ls_tree_record_bytes`) whose type is
/// `blob`, each once, in the order first listed. A gitlink's record (type `commit`) is skipped: its commit lives in
/// another repository, so there is nothing here to fetch. A record `ls_tree_record_bytes` refuses is its Failed.
pub fn listed_blob_ids(stdout: &[u8]) -> Result<Vec<String>, VcsError> {
    let mut ids: Vec<String> = Vec::new();
    for record in stdout.split(|byte| *byte == 0).filter(|record| !record.is_empty()) {
        let (_, kind, id, _) = ls_tree_record_bytes(record)?;
        if kind == "blob" && !ids.iter().any(|seen| seen == id) {
            ids.push(id.to_string());
        }
    }
    Ok(ids)
}
