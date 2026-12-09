use crate::masked_args::masked_args;

#[test]
fn masked_args_masks_each_url_user_part_and_nothing_else() {
    let rows: [(&str, &[&str], &[&str]); 8] = [
        ("plain", &["-c", "diff.autoRefreshIndex=false", "cat-file", "--batch"], &["-c", "diff.autoRefreshIndex=false", "cat-file", "--batch"]),
        ("user and password", &["https://user:secret@host/x"], &["https://***@host/x"]),
        ("user, no path", &["https://user@host"], &["https://***@host"]),
        ("ssh with port", &["ssh://u@h:22/r"], &["ssh://***@h:22/r"]),
        ("@ after the path", &["https://host/a@b"], &["https://host/a@b"]),
        ("config value", &["remote.o.url=https://u:p@h/x"], &["remote.o.url=https://***@h/x"]),
        ("two urls", &["https://a:b@h1/x,https://c@h2/y"], &["https://***@h1/x,https://***@h2/y"]),
        ("scp form", &["git@host:r"], &["git@host:r"]),
    ];
    for (name, args, expected) in rows {
        assert_eq!(masked_args(args), expected, "{name}");
    }
}
