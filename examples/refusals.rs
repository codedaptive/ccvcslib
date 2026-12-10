//! Shows the answers the library gives when a question cannot or must not be answered:
//! `cargo run --example refusals -- <a folder outside any working copy>`.

use ccvcslib::{GitVcs, Vcs, VcsError};
use std::path::{Path, PathBuf};

fn main() -> Result<(), VcsError> {
    let vcs = GitVcs::default();
    let here = Path::new(".");
    let outside = std::env::args().nth(1).map_or_else(std::env::temp_dir, PathBuf::from);

    // A folder that is in no working copy is its own kind of answer, not a parse of git's error text.
    match vcs.working_copy_root(&outside) {
        Err(VcsError::NotAWorkingCopy) => println!("{}: not a working copy", outside.display()),
        Ok(root) => println!("{}: in the working copy {}", outside.display(), root.display()),
        Err(other) => return Err(other),
    }

    // A name that begins with `-` would be read by git as an option. It gets no answer, and git is not run.
    let name = "--output=/tmp/owned";
    match vcs.resolve_revision(here, name)? {
        None => println!("revision {name}: no such revision"),
        Some(found) => println!("revision {name}: {}", found.0),
    }

    // The same holds for a path.
    let head = vcs.revision(here)?;
    match vcs.file_at_revision(here, &head, "--help")? {
        None => println!("file --help at the checked-out revision: nothing there"),
        Some(text) => println!("file --help: {} bytes", text.len()),
    }

    // A revision must be a full id before anything runs; a short one is refused with a reason.
    let short = ccvcslib::Revision(head.0[..7].to_string());
    match vcs.commit_details(here, &short) {
        Err(VcsError::Failed(why)) => println!("commit {}: refused, {}", short.0, why.message),
        Ok(_) => println!("commit {}: answered", short.0),
        Err(other) => return Err(other),
    }

    let version = vcs.system_version(here)?;
    let writes = if version.meets_write_floor { "new enough for the writes" } else { "too old for the writes" };
    println!("git {}: {writes}", version.found);
    Ok(())
}
