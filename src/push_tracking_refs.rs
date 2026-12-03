//! `push_tracking_refs`: the local remote-tracking refs a push moves, read from the remotes' configuration.

/// The local remote-tracking refs a push to `remote` of `remote_refs` moves (spec 69, the one write beyond the
/// question: the local remote-tracking ref the remote's fetch refspec maps a pushed ref to), in push order, each
/// once. `config` is the stdout of `git config -z --get-regexp '^remote\..*\.(url|fetch)$'`: records
/// `<key>\n<value>\0`, the key `remote.<name>.url` or `remote.<name>.fetch`, the name (which may hold dots) between
/// the first `remote.` and the last `.`. The remotes used are the one named `remote` when the configuration has it,
/// else every remote whose url is `remote` exactly: some gits move those remotes' tracking refs on a push to their
/// exact url and some do not, so they are named for their lock paths only; only a remote's name is promised to move
/// them (spec 69). A pushed ref maps through a remote's first positive fetch refspec (`[+]src:dst`, exact or with one
/// `*` on each side) that matches it, unless a negative refspec (`^src`) matches it; a refspec with no `:dst` is
/// skipped. Runs no git.
pub(crate) fn push_tracking_refs(config: &[u8], remote: &str, remote_refs: &[&str]) -> Vec<String> {
    let entries = config_entries(config);
    let named = entries.iter().any(|(name, _, _)| *name == remote);
    let used: Vec<&str> = entries
        .iter()
        .filter(|(name, key, value)| if named { *name == remote } else { *key == "url" && *value == remote })
        .map(|(name, _, _)| *name)
        .collect();
    let mut tracking: Vec<String> = Vec::new();
    for pushed in remote_refs {
        for name in &used {
            let refspecs = entries.iter().filter(|(n, key, _)| n == name && *key == "fetch").map(|(_, _, value)| *value);
            if let Some(dst) = map_through(refspecs, pushed).filter(|dst| !tracking.contains(dst)) {
                tracking.push(dst);
            }
        }
    }
    tracking
}

/// Each record of `config` as its remote name, its variable (`url` or `fetch`) and its value; a record that is not
/// UTF-8 or not a `remote.<name>.<variable>` key is skipped.
fn config_entries(config: &[u8]) -> Vec<(&str, &str, &str)> {
    config
        .split(|byte| *byte == 0)
        .filter_map(|record| std::str::from_utf8(record).ok())
        .filter_map(|record| {
            let (key, value) = record.split_once('\n')?;
            let (name, variable) = key.strip_prefix("remote.")?.rsplit_once('.')?;
            Some((name, variable, value))
        })
        .collect()
}

/// The ref `pushed` maps to through `refspecs`: None when a negative refspec matches it or no positive one does.
fn map_through<'a>(refspecs: impl Iterator<Item = &'a str> + Clone, pushed: &str) -> Option<String> {
    let negated = refspecs
        .clone()
        .filter_map(|refspec| refspec.strip_prefix('^'))
        .any(|src| match_side(src, pushed).is_some());
    if negated {
        return None;
    }
    refspecs.filter(|refspec| !refspec.starts_with('^')).find_map(|refspec| {
        let (src, dst) = refspec.strip_prefix('+').unwrap_or(refspec).split_once(':')?;
        map_one(src, dst, pushed)
    })
}

/// `dst` with the part of `pushed` that `src`'s `*` matched put in its `*`, or `dst` itself when both are exact.
fn map_one(src: &str, dst: &str, pushed: &str) -> Option<String> {
    let matched = match_side(src, pushed)?;
    match (matched, dst.split_once('*')) {
        (None, None) if !dst.is_empty() => Some(dst.to_string()),
        (Some(part), Some((before, after))) => Some(format!("{before}{part}{after}")),
        _ => None,
    }
}

/// Whether `pushed` matches the side `side`: Some(None) for an exact match, Some(Some(part)) for the part its one
/// `*` matched; None when it does not match.
fn match_side<'a>(side: &str, pushed: &'a str) -> Option<Option<&'a str>> {
    let Some((before, after)) = side.split_once('*') else {
        return (side == pushed).then_some(None);
    };
    let part = pushed.strip_prefix(before)?.strip_suffix(after)?;
    Some(Some(part))
}
