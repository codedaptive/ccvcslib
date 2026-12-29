use super::Tree;
use std::ffi::OsStr;
use std::path::{Component, Path};

pub(super) fn child_names<'a>(tree: &'a Tree, parent: &'a Path) -> impl Iterator<Item = &'a OsStr> {
    tree.keys().filter_map(move |key| {
        match key.strip_prefix(parent).ok()?.components().next()? {
            Component::Normal(name) => Some(name),
            _ => None,
        }
    })
}
