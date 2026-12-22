use super::lineage_config_records::lineage_config_records;

/// The last configured trunk branch, unless empty.
pub fn lineage_trunk(config: &[u8]) -> Option<String> {
    lineage_config_records(config)
        .into_iter()
        .rfind(|(key, _)| *key == "ccvcslib.trunk")
        .filter(|(_, value)| !value.is_empty())
        .map(|(_, value)| value.to_owned())
}
