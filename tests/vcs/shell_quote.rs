use std::path::Path;

pub(crate) fn shell_quote(path: &Path) -> String {
    let path = path.to_str().unwrap();
    #[cfg(windows)]
    let path = path.replace('\\', "/");
    format!("'{}'", path.replace('\'', "'\\''"))
}
