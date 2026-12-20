// codechi:test zut
use super::counted_read::CountedRead;
use std::io::Read;
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::Arc;

#[test]
fn reads_preserve_bytes_and_count_both_streams() {
    for (input, other, first, total) in [
        ("", "", 0, 0),
        ("hello world", "", 2, 11),
        ("hi", "there", 2, 7),
        ("", "é", 0, 2),
    ] {
        let seen = Arc::new(AtomicU64::new(0));
        let mut reader = CountedRead { inner: input.as_bytes(), seen: Arc::clone(&seen) };
        let mut buf = [0; 2];
        reader.read_exact(&mut buf[..first]).unwrap();
        assert_eq!(seen.load(Ordering::Relaxed), first as u64, "{input:?}");
        let mut bytes = buf[..first].to_vec();
        reader.read_to_end(&mut bytes).unwrap();
        assert_eq!(bytes, input.as_bytes());
        let mut second = CountedRead { inner: other.as_bytes(), seen: Arc::clone(&seen) };
        bytes.clear();
        second.read_to_end(&mut bytes).unwrap();
        assert_eq!(bytes, other.as_bytes());
        assert_eq!(seen.load(Ordering::Relaxed), total, "{input:?}, {other:?}");
    }
}
