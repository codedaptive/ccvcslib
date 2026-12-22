use ccvcslib_data::ChildActivity;

pub fn child_is_working(seen: Option<ChildActivity>, cpu_before: Option<u64>, output_grew: bool) -> bool {
    output_grew || seen.is_none_or(|a| a.runnable || cpu_before.is_some_and(|before| a.cpu > before))
}
