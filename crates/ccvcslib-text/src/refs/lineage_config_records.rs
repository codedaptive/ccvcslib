pub fn lineage_config_records(config: &[u8]) -> Vec<(&str, &str)> {
    config
        .split(|byte| *byte == 0)
        .filter_map(|record| std::str::from_utf8(record).ok()?.split_once('\n'))
        .collect()
}
