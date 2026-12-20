// codechi:test zut
use crate::batch_check_missing::batch_check_missing;

const A: &str = "8baef1b4abc478178b004d62031cf7fe6db6f903";
const B: &str = "e69de29bb2d1d6434b8b29ae775ad8c2e48c5391";

#[test]
fn batch_check_missing_names_the_missing_ids() {
    let mixed = format!("{A} missing\n{B} blob 12\n");
    let both = format!("{B} missing\n{A} missing\n");
    let present = format!("{A} blob 0\n{B} blob 7\n");
    let rows: [(&str, Vec<&str>); 4] = [
        ("", vec![]),
        (&mixed, vec![A]),
        (&both, vec![B, A]),
        (&present, vec![]),
    ];
    for (stdout, expected) in rows {
        let expected: Vec<String> = expected.into_iter().map(String::from).collect();
        assert_eq!(batch_check_missing(stdout.as_bytes()), expected, "{stdout:?}");
    }
}
