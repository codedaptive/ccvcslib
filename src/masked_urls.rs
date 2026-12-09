//! `masked_urls`: text with each URL's user part masked, the one rule for what a failure shows in its args and its
//! message.

/// `text` with, after each `://`, the text up to the last `@` before the next `://` (or the end) replaced by `***`;
/// text with no `@` there is unchanged. Ending the segment at the next `://` rather than at the first `/`, `?` or `#`
/// masks a password holding an unencoded `/`, `?` or `#` whole, and gives each of two URLs in one text its own mask;
/// a path holding `@` is masked along with the user part. A password holding '://' is masked only after its last
/// '://': `https://user:pa://ss@host/x` gives `https://user:pa://***@host/x`. It serves a failure's args
/// (`masked_args`) and its message (`VcsFailure::new`).
pub(crate) fn masked_urls(text: &str) -> String {
    let mut masked = String::with_capacity(text.len());
    let mut rest = text;
    while let Some(at) = rest.find("://") {
        let (head, tail) = rest.split_at(at + 3);
        masked.push_str(head);
        let end = tail.find("://").unwrap_or(tail.len());
        rest = match tail[..end].rfind('@') {
            Some(user_end) => {
                masked.push_str("***");
                &tail[user_end..]
            }
            None => tail,
        };
    }
    masked.push_str(rest);
    masked
}
