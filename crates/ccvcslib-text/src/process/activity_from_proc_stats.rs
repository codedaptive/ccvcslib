//! A process's activity from the text of its Linux `/proc` stat files, for `read_child_activity`.

use ccvcslib_data::ChildActivity;

/// The activity of a process from its `/proc/<pid>/stat` (`leader`) and the `/proc/<pid>/task/<tid>/stat` of
/// each of its tasks. cpu is the leader's utime plus stime, which count the whole process. runnable is true when
/// the leader's state or any task's state is `R` (running or ready to run); the leader's state is the main
/// thread's, and the only state seen when the task listing cannot be read. A task line that does not parse is
/// skipped. None when the leader does not parse.
pub fn activity_from_proc_stats<'a>(
    leader: &str,
    tasks: impl IntoIterator<Item = &'a str>,
) -> Option<ChildActivity> {
    let fields = fields_after_name(leader)?;
    let user: u64 = fields.get(11)?.parse().ok()?;
    let system: u64 = fields.get(12)?.parse().ok()?;
    Some(ChildActivity {
        cpu: user.saturating_add(system),
        runnable: fields.first().copied() == Some("R")
            || tasks
                .into_iter()
                .any(|task| fields_after_name(task).and_then(|f| f.first().copied()) == Some("R")),
    })
}

/// The fields after the command name: it is in parentheses and may itself hold spaces or parentheses, so they
/// start after the last `)`. Index 0 is the state, 11 and 12 utime and stime.
fn fields_after_name(stat: &str) -> Option<Vec<&str>> {
    Some(stat.get(stat.rfind(')')? + 1..)?.split_whitespace().collect())
}
