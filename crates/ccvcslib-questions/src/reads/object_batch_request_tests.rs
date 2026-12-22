// codechi:test zut
use super::object_batch_request;
use ccvcslib_data::{GitEnvPolicy::Hook, VcsError};
use std::path::Path;

#[test]
fn batch_request_validates_and_orders_ids() {
    for (ids, expected) in [
        (vec![], Ok(None)),
        (vec!["abcd", "HEAD"], Err(VcsError::Failed("not a revision id".into()))),
        (vec!["face", "abcd", "face"], Ok(Some(b"face\nabcd\nface\n".to_vec()))),
    ] {
        let ids: Vec<_> = ids.into_iter().map(String::from).collect();
        let request = object_batch_request(Path::new("repo"), Hook, &ids);
        assert_eq!(request.map(|batch| batch.map(|req| req.stdin.unwrap())), expected, "{ids:?}");
    }
}
