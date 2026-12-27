use ccvcslib_data::VcsError;
use std::path::Path;

pub fn tree_path_bytes(path: &Path) -> Result<&[u8], VcsError> {
    let unusable = || VcsError::Failed(format!("not a usable tree path: {:?}", path.as_os_str()).into());
    #[cfg(unix)]
    let bytes = std::os::unix::ffi::OsStrExt::as_bytes(path.as_os_str());
    #[cfg(not(unix))]
    let bytes = path.to_str().ok_or_else(unusable)?.as_bytes();
    if bytes.is_empty() || bytes.ends_with(b"/") || bytes.contains(&0) {
        return Err(unusable());
    }
    if bytes.split(|&byte| byte == b'/').any(|segment| matches!(segment, b"." | b"..")) {
        return Err(unusable());
    }
    Ok(bytes)
}
