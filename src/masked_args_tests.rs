// codechi:test zut
use crate::masked_args::masked_args;

#[test]
fn masked_args_masks_each_url_up_to_its_last_at() {
    let args = ["fetch", "https://user:pa/ss@host/x", "--depth=1"];
    assert_eq!(masked_args(&args), ["fetch", "https://***@host/x", "--depth=1"]);
}
