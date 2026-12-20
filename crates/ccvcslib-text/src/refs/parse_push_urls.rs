//! `parse_push_urls`: `git remote get-url --push --all`'s output read as its URLs.

use ccvcslib_data::VcsError;

/// One URL per `\n`-ended line, in git's order, each exactly as printed (nothing trimmed, so a CR before the line
/// feed stays); empty output is no URLs. Failed when the output is not UTF-8, since callers compare the exact text and
/// a lossy URL would compare wrong, or lacks its final newline.
pub fn parse_push_urls(stdout: &[u8]) -> Result<Vec<String>, VcsError> {
    let Ok(text) = std::str::from_utf8(stdout) else {
        return Err(VcsError::Failed("remote URLs that are not UTF-8".into()));
    };
    if text.is_empty() {
        return Ok(Vec::new());
    }
    let Some(body) = text.strip_suffix('\n') else {
        return Err(VcsError::Failed("remote URLs without their final newline".into()));
    };
    Ok(body.split('\n').map(str::to_string).collect())
}
