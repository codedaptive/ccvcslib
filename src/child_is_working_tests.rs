// codechi:test zut
use super::child_is_working::child_is_working;
use super::ChildActivity;

#[test]
fn a_child_is_working_when_runnable_or_its_cpu_or_output_grew_or_it_cannot_be_read() {
    let idle = |cpu| Some(ChildActivity { cpu, runnable: false });
    let rows = [
        ("unknown reading", None, Some(5), false, true),
        ("unknown reading on the first look", None, None, false, true),
        ("runnable", Some(ChildActivity { cpu: 5, runnable: true }), Some(5), false, true),
        ("cpu grew", idle(6), Some(5), false, true),
        ("cpu same and not runnable", idle(5), Some(5), false, false),
        ("first reading, not runnable", idle(5), None, false, false),
        ("output grew, not runnable, cpu same", idle(5), Some(5), true, true),
        ("output grew on the first look", idle(5), None, true, true),
        ("none of the three", idle(5), Some(5), false, false),
    ];
    let wrong: Vec<_> = rows
        .iter()
        .filter(|(_, seen, before, output_grew, expected)| child_is_working(*seen, *before, *output_grew) != *expected)
        .map(|(name, ..)| *name)
        .collect();
    assert!(wrong.is_empty(), "rows answered wrong: {wrong:?}");
}
