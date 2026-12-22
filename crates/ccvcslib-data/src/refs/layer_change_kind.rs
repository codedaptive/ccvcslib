/// How a path differs from the layer above.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LayerChangeKind {
    /// A new path.
    Added,
    /// A changed path, including a change of type.
    Modified,
    /// A removed path.
    Deleted,
}
