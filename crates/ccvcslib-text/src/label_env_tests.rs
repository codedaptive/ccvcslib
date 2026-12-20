// codechi:test zut
use super::label_env::label_env;
use ccvcslib_data::{OperationLabel, VcsError};

#[test]
fn label_env_sets_an_allowed_label_and_refuses_the_rest() {
    let allowed = OperationLabel { name: "MORTAR_OP".into(), value: "land-42".into() };
    let refused = OperationLabel { name: "GIT_DIR".into(), value: "/tmp".into() };
    assert_eq!(label_env(None), Ok(None), "none");
    assert_eq!(label_env(Some(&allowed)), Ok(Some(("MORTAR_OP", Some("land-42")))), "allowed");
    assert_eq!(label_env(Some(&refused)), Err(VcsError::Failed("label not allowed".into())), "refused");
}
