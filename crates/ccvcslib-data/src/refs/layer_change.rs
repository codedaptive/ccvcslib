use crate::{LayerChangeKind, Revision};

/// One difference from the tree of the layer above.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LayerChange {
    /// The repository-relative path.
    pub path: String,
    /// How the path changed.
    pub kind: LayerChangeKind,
    /// The new content's object id, absent for deletions.
    pub blob: Option<Revision>,
}
