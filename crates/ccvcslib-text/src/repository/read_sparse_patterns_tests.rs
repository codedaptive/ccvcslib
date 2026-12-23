// codechi:test zut
use super::read_sparse_patterns;
use ccvcslib_data::VcsError::Failed;
use std::path::Path;

#[test]
fn reads_full_patterns() {
    for (bytes, expected) in [
        (b"\xEF\xBB\xBF/bom\n# comment\n\n   \n/b/c/   \n\\#hash\n**/*.md\nend\\ \n!\n/\n!/x/\ncr\r\n\r\nlast".as_slice(),
            Ok(vec!["/bom", "", "/b/c/", "\\#hash", "**/*.md", "end\\ ", "!", "/", "!/x/", "cr", "", "last"])),
        (b"", Ok(vec![])),
        (b"\xEF\xBB\xBF", Ok(vec![])),
        (b"a\\", Ok(vec!["a\\"])),
        (b"a\t  \na\t\n", Ok(vec!["a\t", "a\t"])),
        (b"\\ \\   \n\\\\  \n", Ok(vec!["\\ \\ ", "\\\\"])),
        (b"ok\n#\xff\n", Err(Failed("not UTF-8: patterns".into()))),
    ] {
        assert_eq!(read_sparse_patterns(Path::new("patterns"), bytes),
            expected.map(|lines| lines.into_iter().map(String::from).collect()), "{bytes:?}");
    }
}
