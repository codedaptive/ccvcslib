use super::child_names::child_names;
use super::Tree;
use std::path::Path;

pub(super) fn implicit_folder(tree: &Tree, key: &Path) -> bool {
    !tree.contains_key(key)
        && (key.as_os_str().is_empty() || child_names(tree, key).next().is_some())
}
