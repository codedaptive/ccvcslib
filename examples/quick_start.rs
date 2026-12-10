//! Asks a few questions of the working copy the example is run in: `cargo run --example quick_start`.

use ccvcslib::{GitVcs, Vcs, VcsError};
use std::path::Path;

fn main() -> Result<(), VcsError> {
    let vcs = GitVcs::default();
    let dir = Path::new(".");

    let root = vcs.working_copy_root(dir)?;
    let head = vcs.revision(dir)?;
    println!("working copy {} at {}", root.display(), head.0);

    let files = vcs.files(dir)?;
    println!("{} tracked, {} untracked", files.tracked.len(), files.untracked.len());
    for path in vcs.dirty_paths(dir)? {
        println!("changed: {path}");
    }

    let version = vcs.system_version(dir)?;
    if !version.meets_write_floor {
        println!("git {} is older than the writes need", version.found);
    }
    Ok(())
}
