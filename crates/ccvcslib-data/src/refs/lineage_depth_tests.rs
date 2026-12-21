// codechi:test zut
use crate::{Layer, Lineage, Revision};

#[test]
fn depth_counts_layers_above_the_base() {
    let layer = Layer { branch: None, commit: Revision("a".into()), base: None, changes: vec![] };
    for (lineage, expected) in [
        (Lineage::Flat, 0),
        (Lineage::Layers(vec![]), 0),
        (Lineage::Layers(vec![layer.clone()]), 0),
        (Lineage::Layers(vec![layer; 3]), 2),
    ] {
        assert_eq!(lineage.depth(), expected, "{lineage:?}");
    }
}
