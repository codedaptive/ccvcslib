use crate::{LayerChange, Revision};

/// One layer of a branch lineage.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Layer {
    /// The branch name, if any.
    pub branch: Option<String>,
    /// The layer's tip.
    pub commit: Revision,
    /// The merge base with the layer above, if any.
    pub base: Option<Revision>,
    /// Tree changes from the layer above, empty at the origin.
    pub changes: Vec<LayerChange>,
}
