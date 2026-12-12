use super::ChildActivity;

pub(crate) fn child_is_working(seen: Option<ChildActivity>, cpu_before: Option<u64>, output_grew: bool) -> bool {
    output_grew || seen.is_none_or(|a| a.runnable || cpu_before.is_some_and(|before| a.cpu > before))
}
