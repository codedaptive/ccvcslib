// codechi:test zut
use crate::scripted_output;

#[test]
fn scripted_output_preserves_code_and_both_streams() {
    for code in [0, 1, 42, 128, 255] {
        let output = scripted_output(code, b"\x00out\xff", b"err\n");
        assert_eq!(output.status.code(), Some(code));
        assert_eq!(output.stdout, b"\x00out\xff");
        assert_eq!(output.stderr, b"err\n");
    }
}
