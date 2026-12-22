// codechi:test zut
use crate::index_env_pairs::index_env_pairs;

#[test]
fn unit_a_index_env_pairs_name_the_index_and_turn_split_index_off() {
    assert_eq!(
        index_env_pairs("/repo/.git/ccvcslib-fill-1-2-3.index"),
        [
            ("GIT_INDEX_FILE", Some("/repo/.git/ccvcslib-fill-1-2-3.index")),
            ("GIT_CONFIG_COUNT", Some("1")),
            ("GIT_CONFIG_KEY_0", Some("core.splitIndex")),
            ("GIT_CONFIG_VALUE_0", Some("false")),
        ]
    );
}
