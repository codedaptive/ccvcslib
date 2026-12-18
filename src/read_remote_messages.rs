use super::masked_urls::masked_urls;

pub(crate) fn read_remote_messages(stderr: &[u8]) -> Vec<String> {
    String::from_utf8_lossy(stderr)
        .split(['\n', '\r'])
        .filter_map(|line| line.strip_prefix("remote:"))
        .map(|message| {
            let message = message.strip_prefix(' ').unwrap_or(message).trim_end();
            let message = message.strip_suffix("\x1b[K").unwrap_or(message);
            masked_urls(message.trim_end())
        })
        .collect()
}
