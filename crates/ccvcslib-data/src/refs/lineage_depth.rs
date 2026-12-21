use crate::Lineage;

impl Lineage {
    /// The number of layers above the folder's own layer.
    pub fn depth(&self) -> usize {
        match self {
            Self::Flat => 0,
            Self::Layers(layers) => layers.len().saturating_sub(1),
        }
    }
}
