// codechi:test zut
use crate::activity_from_proc_stats::activity_from_proc_stats;
use crate::child_activity::ChildActivity;

fn stat(comm: &str, state: char, utime: u64, stime: u64) -> String {
    format!(
        "1234 ({comm}) {state} 1 1234 1234 0 -1 4194560 100 0 0 0 {utime} {stime}{}",
        " 0".repeat(37)
    )
}

#[test]
fn activity_from_proc_stats_reads_cpu_from_the_leader_and_runnable_from_any_task() {
    let cases = [
        (
            "sleeping leader with running task",
            stat("git", 'S', 7, 5),
            vec![stat("git", 'S', 1, 2), stat("worker", 'R', 90, 80)],
            Some(ChildActivity { cpu: 12, runnable: true }),
        ),
        (
            "all tasks sleeping or waiting",
            stat("git", 'S', 7, 5),
            vec![stat("git", 'S', 1, 2), stat("worker", 'D', 3, 4)],
            Some(ChildActivity { cpu: 12, runnable: false }),
        ),
        (
            "running leader without tasks",
            stat("git", 'R', 7, 5),
            vec![],
            Some(ChildActivity { cpu: 12, runnable: true }),
        ),
        (
            "command with spaces and parentheses",
            stat("git (x) y", 'R', 7, 5),
            vec![stat("worker (x) y", 'R', 0, 0)],
            Some(ChildActivity { cpu: 12, runnable: true }),
        ),
        (
            "garbled task before running task",
            stat("git", 'S', 7, 5),
            vec!["garbage".to_string(), stat("worker", 'R', 0, 0)],
            Some(ChildActivity { cpu: 12, runnable: true }),
        ),
        (
            "task with no state is skipped",
            stat("git", 'S', 7, 5),
            vec!["1234 (git)  ".to_string(), stat("worker", 'R', 0, 0)],
            Some(ChildActivity { cpu: 12, runnable: true }),
        ),
        (
            "task state must be exactly R",
            stat("git", 'S', 7, 5),
            vec!["1234 (git) RR".to_string()],
            Some(ChildActivity { cpu: 12, runnable: false }),
        ),
        ("leader has too few fields", "1234 (git) S 1 2".to_string(), vec![], None),
        (
            "leader has nonnumeric utime",
            "1234 (git) S 1 1234 1234 0 -1 4194560 100 0 0 0 nope 5".to_string(),
            vec![],
            None,
        ),
        (
            "leader has nonnumeric stime",
            "1234 (git) S 1 1234 1234 0 -1 4194560 100 0 0 0 7 nope".to_string(),
            vec![],
            None,
        ),
        ("leader has no closing parenthesis", "1234 (git S 1 2".to_string(), vec![], None),
        (
            "cpu saturates",
            stat("git", 'S', u64::MAX, 1),
            vec![stat("git", 'S', 0, 0)],
            Some(ChildActivity { cpu: u64::MAX, runnable: false }),
        ),
    ];

    for (name, leader, tasks, expected) in cases {
        assert_eq!(
            activity_from_proc_stats(&leader, tasks.iter().map(String::as_str)),
            expected,
            "{name}"
        );
    }
}
