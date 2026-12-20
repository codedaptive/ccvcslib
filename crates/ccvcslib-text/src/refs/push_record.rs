//! `push_record`: one line of `git push --porcelain` read as the ref it reports and its outcome.

use ccvcslib_data::{PushOutcome, PushRefusal};

/// A record line `<flag>\t<from>:<to>\t<summary>` read as `(to, outcome)`, `to` being the text after the first `:`
/// of the second field. Flags ` ` (fast-forward), `+` (forced), `-` (deleted) and `*` (new) are Pushed, `=` is
/// UpToDate, and `!` is Refused, read from the summary: "(stale info)" is Stale, "(non-fast-forward)" or
/// "(fetch first)" NotFastForward, "hook declined)" (git's "(pre-receive hook declined)" and "(hook declined)")
/// HookDeclined, "(atomic push failed)" (a ref an all-or-none push left unpushed because another was refused)
/// Other("atomic push failed"), and any other the summary verbatim as Other. None for any other line: `To <url>`,
/// `Done`, a blank line, an unknown flag.
pub fn push_record(line: &str) -> Option<(&str, PushOutcome)> {
    let mut fields = line.splitn(3, '\t');
    let (flag, refs, summary) = (fields.next()?, fields.next()?, fields.next()?);
    let (_, to) = refs.split_once(':')?;
    let outcome = match flag {
        " " | "+" | "-" | "*" => PushOutcome::Pushed,
        "=" => PushOutcome::UpToDate,
        "!" => PushOutcome::Refused(refusal(summary)),
        _ => return None,
    };
    Some((to, outcome))
}

/// The reason a `!` record's summary gives.
fn refusal(summary: &str) -> PushRefusal {
    if summary.contains("(stale info)") {
        PushRefusal::Stale
    } else if summary.contains("(non-fast-forward)") || summary.contains("(fetch first)") {
        PushRefusal::NotFastForward
    } else if summary.contains("hook declined)") {
        PushRefusal::HookDeclined
    } else if summary.contains("(atomic push failed)") {
        PushRefusal::Other("atomic push failed".into())
    } else {
        PushRefusal::Other(summary.to_string())
    }
}
