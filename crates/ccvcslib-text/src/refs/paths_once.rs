use std::path::PathBuf;

pub fn paths_once(paths: Vec<PathBuf>) -> Vec<PathBuf> {
    let mut once = Vec::with_capacity(paths.len());
    for path in paths {
        if !once.contains(&path) {
            once.push(path);
        }
    }
    once
}
