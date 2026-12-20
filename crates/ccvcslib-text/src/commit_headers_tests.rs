// codechi:test zut
use crate::commit_headers::commit_headers;
use ccvcslib_data::VcsError;

type Headers = (Vec<(&'static str, &'static str)>, Option<&'static str>);

#[test]
fn commit_headers_splits_headers_and_message() {
    let rows: Vec<(&str, &str, Result<Headers, VcsError>)> = vec![
        ("headers and message", "tree t\nparent p\n\nmsg\n", Ok((vec![("tree", "t"), ("parent", "p")], Some("msg\n")))),
        ("headers to the end", "tree t\nauthor a b\n", Ok((vec![("tree", "t"), ("author", "a b")], None))),
        ("unterminated", "tree t", Err(VcsError::Failed("commit header is not terminated".into()))),
        ("a continuation line", "gpgsig x\n y\n\nm", Ok((vec![("gpgsig", "x"), ("", "y")], Some("m")))),
        ("an empty message", "tree t\n\n", Ok((vec![("tree", "t")], Some("")))),
    ];
    let text = |bytes: &[u8]| String::from_utf8(bytes.to_vec()).unwrap();
    for (name, object, expected) in rows {
        let actual = commit_headers(object.as_bytes()).map(|(headers, message)| {
            (headers.iter().map(|(k, v)| (text(k), text(v))).collect::<Vec<_>>(), message.map(text))
        });
        let expected = expected.map(|(headers, message)| {
            (headers.iter().map(|(k, v)| (k.to_string(), v.to_string())).collect::<Vec<_>>(), message.map(String::from))
        });
        assert_eq!(actual, expected, "{name}");
    }
}
