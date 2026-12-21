use crate::Layer;

/// The lineage of a branch.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Lineage {
    /// No layers.
    Flat,
    /// The layers in the lineage.
    Layers(Vec<Layer>),
}
