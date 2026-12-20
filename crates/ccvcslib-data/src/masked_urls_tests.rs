// codechi:test zut
use crate::masked_urls::masked_urls;

#[test]
fn masked_urls_masks_each_url_up_to_its_last_at() {
    let rows: [(&str, &str, &str); 14] = [
        ("plain", "diff.autoRefreshIndex=false", "diff.autoRefreshIndex=false"),
        ("user and password", "https://user:secret@host/x", "https://***@host/x"),
        ("@ in password", "https://user:p@ss@host/x", "https://***@host/x"),
        ("user, no path", "https://user@host", "https://***@host"),
        ("ssh with port", "ssh://u@h:22/r", "ssh://***@h:22/r"),
        ("@ after the path", "https://host/a@b", "https://***@b"),
        ("slash in password", "https://user:pa/ss@host/x", "https://***@host/x"),
        ("question in password", "https://user:pa?ss@host/x", "https://***@host/x"),
        ("hash in password", "https://user:pa#ss@host/x", "https://***@host/x"),
        ("'://' in password", "https://user:pa://ss@host/x", "https://user:pa://***@host/x"),
        ("config value", "remote.o.url=https://u:p@h/x", "remote.o.url=https://***@h/x"),
        ("two urls", "https://a:b@h1/x,https://c@h2/y", "https://***@h1/x,https://***@h2/y"),
        ("two urls, slash in first password", "https://a:p/q@h1/x,https://c@h2/y", "https://***@h1/x,https://***@h2/y"),
        ("scp form", "git@host:r", "git@host:r"),
    ];
    let failures: Vec<_> = rows.into_iter().filter_map(|(name, text, expected)| {
        let actual = masked_urls(text);
        (actual != expected).then_some((name, actual, expected))
    }).collect();
    assert!(failures.is_empty(), "masking rows (name, actual, expected): {failures:#?}");
}
