// codechi:test zut
use super::check_full_revision_id::check_full_revision_id;
use ccvcslib_data::{Revision, VcsError};

#[test]
fn check_full_revision_id_refuses_all_but_a_full_id() {
    let refused = Err(VcsError::Failed("not a revision id".into()));
    for (id, answer) in [
        ("0123456789abcdef0123456789abcdef01234567", Ok(())),
        ("0123456789abcdef0123456789abcdef0123456789abcdef0123456789abcdef", Ok(())),
        ("0123456789ABCDEF0123456789ABCDEF01234567", Ok(())),
        ("0123456789abcdef0123456789abcdef0123456", refused.clone()),
        ("0123456789abcdef0123456789abcdef012345678", refused.clone()),
        ("0123456789abcdef0123456789abcdef0123456g", refused.clone()),
        ("", refused.clone()),
        ("-123456789abcdef0123456789abcdef01234567", refused.clone()),
    ] {
        assert_eq!(check_full_revision_id(&Revision(id.into())), answer, "{id:?}");
    }
}
