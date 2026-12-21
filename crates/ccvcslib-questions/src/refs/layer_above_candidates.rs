use ccvcslib_text::{lineage_config_records, lineage_trunk};

pub(crate) fn layer_above_candidates(config: &[u8], branch: Option<&str>) -> Vec<String> {
    let trunk = lineage_trunk(config);
    let Some(branch) = branch else {
        return trunk.into_iter().collect();
    };
    let (mut parent, mut remote, mut merge) = ("", "", "");
    for (key, value) in lineage_config_records(config) {
        match key.strip_prefix("branch.").and_then(|s| s.strip_prefix(branch)) {
            Some(".ccvcslibparent") => parent = value,
            Some(".remote") => remote = value,
            Some(".merge") => merge = value,
            _ => continue,
        }
    }
    let upstream = merge.strip_prefix("refs/heads/").filter(|_| remote == ".");
    let mut candidates = Vec::new();
    for name in [Some(parent), upstream, trunk.as_deref().filter(|t| *t != branch)].into_iter().flatten() {
        if !name.is_empty() && !candidates.contains(&name) {
            candidates.push(name);
        }
    }
    candidates.into_iter().map(str::to_owned).collect()
}
