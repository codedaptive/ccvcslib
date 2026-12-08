//! `index_has_skip_worktree`: whether a git index file holds an entry marked skip-worktree.

/// Read from an index file's bytes with ids `hash_len` bytes long: Some(true) at the first entry marked
/// skip-worktree, Some(false) when no entry is, None for anything this reader does not handle, which the caller
/// answers by asking git. Handled: signature `DIRC`, versions 2, 3 and 4. Each entry is 40 bytes of stat fields, the
/// id, a BE u16 flags word (0x4000 extended), in versions 3 and 4 a BE u16 extended-flags word when extended
/// (0x4000 skip-worktree), then the name: NUL-terminated and padded with NULs to a multiple of 8 from the entry's
/// start in versions 2 and 3; in version 4 a prefix-length varint and a NUL-terminated suffix, unpadded. An extended
/// entry in version 2 is broken (None). After the entries, the extensions up to the trailing checksum are walked: a
/// split index's `link` extension is None, since the marks of its shared index are not here. Anything short or out
/// of bounds is None; the checksum is not checked.
pub(crate) fn index_has_skip_worktree(index: &[u8], hash_len: usize) -> Option<bool> {
    if index.get(..4)? != b"DIRC" {
        return None;
    }
    let version = be_u32(index, 4)?;
    if !(2..=4).contains(&version) {
        return None;
    }
    let mut at = 12;
    for _ in 0..be_u32(index, 8)? {
        match entry_end(index, at, version, hash_len)? {
            Some(next) => at = next,
            None => return Some(true),
        }
    }
    unlinked_extensions(index, at, hash_len)
}

/// Where the entry starting at `at` ends, or None inside the Some when it is marked skip-worktree.
fn entry_end(index: &[u8], at: usize, version: u32, hash_len: usize) -> Option<Option<usize>> {
    let flags_at = at.checked_add(hash_len.checked_add(40)?)?;
    let flags = be_u16(index, flags_at)?;
    let mut name_at = flags_at + 2;
    if flags & 0x4000 != 0 {
        if version == 2 {
            return None;
        }
        if be_u16(index, name_at)? & 0x4000 != 0 {
            return Some(None);
        }
        name_at += 2;
    }
    if version == 4 {
        let varint_len = index.get(name_at..)?.iter().position(|byte| byte & 0x80 == 0)? + 1;
        return Some(Some(nul_after(index, name_at + varint_len)? + 1));
    }
    let unpadded = nul_after(index, name_at)? - at;
    Some(Some(at + (unpadded + 8) / 8 * 8))
}

/// Some(false) when the extensions from `at` reach exactly the trailing checksum with no `link` among them.
fn unlinked_extensions(index: &[u8], mut at: usize, hash_len: usize) -> Option<bool> {
    let end = index.len().checked_sub(hash_len)?;
    while at < end {
        if index.get(at..at + 4)? == b"link" {
            return None;
        }
        let size = usize::try_from(be_u32(index, at + 4)?).ok()?;
        at = at.checked_add(8)?.checked_add(size)?;
    }
    (at == end).then_some(false)
}

/// The index of the first NUL at or after `from`.
fn nul_after(index: &[u8], from: usize) -> Option<usize> {
    Some(from + index.get(from..)?.iter().position(|&byte| byte == 0)?)
}

fn be_u32(bytes: &[u8], at: usize) -> Option<u32> {
    Some(u32::from_be_bytes(bytes.get(at..at.checked_add(4)?)?.try_into().ok()?))
}

fn be_u16(bytes: &[u8], at: usize) -> Option<u16> {
    Some(u16::from_be_bytes(bytes.get(at..at.checked_add(2)?)?.try_into().ok()?))
}
