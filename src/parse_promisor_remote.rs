//! `parse_promisor_remote`: the promisor remote a partial clone fetches its missing objects from, for question 63's
//! prefetch.

/// Reads the records of `git config -z --get-regexp '^(extensions\.partialclone|remote\..+\.promisor)$'`, each
/// `<key>\n<value>` NUL-ended (`<key>` alone for a key set with no value), keys as git prints them (section and key
/// lowercased, a remote's name as written). The last `extensions.partialclone` value, when it is not empty (git keeps
/// the last value it reads, and that remote is the one it asks first); else the name of the first
/// `remote.<name>.promisor` that is a git true (`true`, `yes`, `on` or `1` in any case, or no value at all), the name
/// being what lies between `remote.` and the last `.promisor`. None when neither is there.
pub(crate) fn parse_promisor_remote(stdout: &[u8]) -> Option<String> {
    let text = String::from_utf8_lossy(stdout);
    let records: Vec<(&str, Option<&str>)> = text
        .split('\0')
        .filter(|record| !record.is_empty())
        .map(|record| record.split_once('\n').map_or((record, None), |(key, value)| (key, Some(value))))
        .collect();
    let partial_clone = records.iter().rev().find(|(key, _)| *key == "extensions.partialclone");
    let promisor = || {
        records
            .iter()
            .filter(|(_, value)| value.is_none_or(is_git_true))
            .find_map(|(key, _)| key.strip_prefix("remote.")?.strip_suffix(".promisor").filter(|name| !name.is_empty()))
    };
    partial_clone.and_then(|(_, value)| value.filter(|name| !name.is_empty())).or_else(promisor).map(String::from)
}

fn is_git_true(value: &str) -> bool {
    ["true", "yes", "on", "1"].iter().any(|word| value.eq_ignore_ascii_case(word))
}
