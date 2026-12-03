use super::child_is_working::child_is_working;
use super::ChildActivity;

#[test]
fn a_child_is_working_when_runnable_or_its_cpu_grew_or_it_cannot_be_read() {
    let idle = |cpu| Some(ChildActivity { cpu, runnable: false });
    let rows = [
        ("unknown reading", None, Some(5), true),
        ("unknown reading on the first look", None, None, true),
        ("runnable", Some(ChildActivity { cpu: 5, runnable: true }), Some(5), true),
        ("cpu grew", idle(6), Some(5), true),
        ("cpu same and not runnable", idle(5), Some(5), false),
        ("first reading, not runnable", idle(5), None, false),
    ];
    let wrong: Vec<_> = rows
        .iter()
        .filter(|(_, seen, before, expected)| child_is_working(*seen, *before) != *expected)
        .map(|(name, ..)| *name)
        .collect();
    assert!(wrong.is_empty(), "rows answered wrong: {wrong:?}");
}
