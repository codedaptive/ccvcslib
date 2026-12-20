//! `index_info_stdin`: the input `git update-index -z --index-info` reads to set or remove `tree_with_paths`' paths
//! or to set `tree_of_entries`' entries.

use super::mode_of::mode_of;
use ccvcslib_data::TreeEntry;

/// One line per entry, in the order given, each ended by NUL (`-z`) and holding the path's bytes as given. Pure:
/// nothing runs. A present entry is `<mode> SP <id> TAB <path>`, its mode `mode_of(kind)` (File 100644,
/// ExecutableFile 100755, Link 120000, NestedRepository 160000) and its id the entry's object, which git records as
/// given. An absent entry is git's remove line, `0 SP <id_len zeros> TAB <path>`: mode 0 removes the path, and the
/// zero id must have the repository's id length (40 for sha1, 64 for sha256), so the caller passes its base id's.
/// A Folder entry has no index line (`mode_of` answers none) and is left out: an index holds the files under a
/// folder, not the folder, and `git_tree_with_paths` and `refuse_tree_entries` refuse a folder before this input is
/// built.
pub fn index_info_stdin(entries: &[(&str, Option<&TreeEntry>)], id_len: usize) -> Vec<u8> {
    let mut input = Vec::new();
    for (path, entry) in entries {
        let header = match entry {
            None => format!("0 {}\t", "0".repeat(id_len)),
            Some(entry) => match mode_of(entry.kind) {
                Some(mode) => format!("{mode} {}\t", entry.id.0),
                None => continue,
            },
        };
        input.extend_from_slice(header.as_bytes());
        input.extend_from_slice(path.as_bytes());
        input.push(0);
    }
    input
}
