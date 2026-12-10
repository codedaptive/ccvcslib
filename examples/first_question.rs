//! Asks one question of any repository: which revision is checked out. `cargo run --example first_question -- <folder>`.

use ccvcslib::{GitVcs, Vcs, VcsError};
use std::path::PathBuf;

fn main() -> Result<(), VcsError> {
    let dir = PathBuf::from(std::env::args().nth(1).unwrap_or_else(|| ".".into()));
    let head = GitVcs::default().revision(&dir)?;
    println!("{} is at {}", dir.display(), head.0);
    Ok(())
}
