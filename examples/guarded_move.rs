//! Moves a ref only when it is where the caller expects, so two writers cannot overwrite each other:
//! `cargo run --example guarded_move`. It makes `refs/demo/pointer` in the repository it is run in, then removes it.

use ccvcslib::{Expected, GitVcs, MoveRefsOutcome, RefMove, Vcs, VcsError};
use std::path::Path;

const NAME: &str = "refs/demo/pointer";

fn main() -> Result<(), VcsError> {
    let vcs = GitVcs::default();
    let dir = Path::new(".");

    let version = vcs.system_version(dir)?;
    if !version.meets_write_floor {
        println!("git {} is older than the writes need", version.found);
        return Ok(());
    }
    let head = vcs.revision(dir)?;

    // The first writer makes the ref, saying it must not exist yet.
    let make = [RefMove { name: NAME.to_string(), expected: Expected::MustNotExist, new: Some(head.clone()) }];
    report("first writer, expecting no ref", &vcs.move_refs(dir, &make, None)?);

    // A second writer with the same belief is now wrong. Nothing moves, and it is told which ref was stale.
    report("second writer, expecting no ref", &vcs.move_refs(dir, &make, None)?);

    let now = vcs.ref_value(dir, NAME)?.map_or_else(|| "absent".to_string(), |r| r.0);
    println!("{NAME} is at {now}");

    // Removing it names the value it must still have.
    let remove = RefMove { name: NAME.to_string(), expected: Expected::At(head), new: None };
    report("remove, expecting that value", &vcs.move_refs(dir, &[remove], None)?);
    Ok(())
}

fn report(who: &str, outcome: &MoveRefsOutcome) {
    match outcome {
        MoveRefsOutcome::Moved => println!("{who}: moved"),
        MoveRefsOutcome::Stale { name } => println!("{who}: nothing moved, {name} was not as expected"),
    }
}
