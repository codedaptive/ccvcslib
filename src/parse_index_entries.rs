//! `parse_index_entries`: the index entries of `git ls-files -s -z` output, every stage kept.

use super::index_record::IndexRecord;
use super::is_full_revision_id::is_full_revision_id;
use super::kind_of_mode::kind_of_mode;
use super::parse_index_records::parse_index_records;
use super::path_from_bytes::path_from_bytes;
use super::{IndexEntry, Revision, VcsError};

/// One entry per record of `stdout`, in git's order, an unmerged path's stages each kept (no path is merged into
/// one). Failed, naming the record, for a record `parse_index_records` cannot read, a mode other than the four git
/// writes, an object that is not a full id, or a stage other than 0 to 3: an answer that cannot be used is not given
/// in part.
pub(crate) fn parse_index_entries(stdout: &[u8]) -> Result<Vec<IndexEntry>, VcsError> {
    parse_index_records(stdout)?.into_iter().map(read_entry).collect()
}

/// The entry one record stands for, or Failed with the record and what is wrong with it.
fn read_entry(record: IndexRecord) -> Result<IndexEntry, VcsError> {
    let failed = |why: &str| {
        let IndexRecord { mode, object, stage, path } = &record;
        let path = String::from_utf8_lossy(path);
        VcsError::Failed(format!("the index record {mode} {object} {stage}\t{path} {why}").into())
    };
    let kind = kind_of_mode(&record.mode).ok_or_else(|| failed("has a mode git does not write"))?;
    if !is_full_revision_id(&record.object) {
        return Err(failed("does not record a full object id"));
    }
    let stage = match record.stage.as_str() {
        "0" => 0,
        "1" => 1,
        "2" => 2,
        "3" => 3,
        _ => return Err(failed("has a stage other than 0 to 3")),
    };
    Ok(IndexEntry { path: path_from_bytes(&record.path)?, kind, id: Revision(record.object), stage })
}
