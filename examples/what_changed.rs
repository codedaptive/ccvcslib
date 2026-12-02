//! Says what changed between two revisions of the working copy it is run in, and who made the later one:
//! `cargo run --example what_changed -- HEAD~1 HEAD`.

use ccvcslib::{ChangeKind, GitVcs, Vcs, VcsError};
use std::path::Path;

fn main() -> Result<(), VcsError> {
    let vcs = GitVcs::default();
    let dir = Path::new(".");
    let mut names = std::env::args().skip(1);
    let from_name = names.next().unwrap_or_else(|| "HEAD~1".to_string());
    let to_name = names.next().unwrap_or_else(|| "HEAD".to_string());

    let Some(from) = vcs.resolve_revision(dir, &from_name)? else {
        println!("no revision is named {from_name}");
        return Ok(());
    };
    let Some(to) = vcs.resolve_revision(dir, &to_name)? else {
        println!("no revision is named {to_name}");
        return Ok(());
    };

    let commit = vcs.commit_details(dir, &to)?;
    let subject = commit.message.lines().next().unwrap_or("");
    println!("{to_name}: \"{subject}\" by {}", commit.author.name);

    // `changed_between` reports a moved file as a delete and an add; `changes` is the question that follows renames.
    for change in vcs.changed_between(dir, &from, &to)? {
        match change.kind {
            ChangeKind::Added => println!("  added    {}", change.path),
            ChangeKind::Changed => println!("  changed  {}", change.path),
            ChangeKind::Deleted => println!("  deleted  {}", change.path),
            ChangeKind::Renamed { from } => println!("  renamed  {from} -> {}", change.path),
        }
    }

    let before = vcs.file_at_revision(dir, &from, "README.md")?;
    let after = vcs.file_at_revision(dir, &to, "README.md")?;
    let lines = |text: Option<String>| text.map_or(0, |t| t.lines().count());
    println!("README.md: {} lines at {from_name}, {} at {to_name}", lines(before), lines(after));
    Ok(())
}
