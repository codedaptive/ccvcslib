use std::collections::BTreeSet;

pub const DATA: &str = "ccvcslib-data";
pub const TEXT: &str = "ccvcslib-text";
pub const API: &str = "ccvcslib-api";
pub const RUN_API: &str = "ccvcslib-run-api";
pub const GIT_RUN: &str = "ccvcslib-git-run";
pub const QUESTIONS: &str = "ccvcslib-questions";
pub const ROOT: &str = "ccvcslib";

const LAYERS: &[(&str, &[&str])] = &[
    (DATA, &[]),
    (TEXT, &[DATA]),
    (API, &[DATA]),
    (RUN_API, &[DATA]),
    (GIT_RUN, &[DATA, TEXT, RUN_API]),
    (QUESTIONS, &[DATA, TEXT, RUN_API]),
    (ROOT, &[DATA, TEXT, API, RUN_API, GIT_RUN, QUESTIONS]),
];
const KINDS: &[&str] = &["data", "pure", "interface", "implementation", "logic", "program"];
pub const ALLOWLIST: &[(&str, &str)] = &[("ccvcslib-questions", "ccvcslib-git-run")];

pub struct Package<'a> {
    pub name: &'a str,
    pub kind: Option<&'a str>,
    pub deps: Vec<&'a str>,
}

pub fn refusals(packages: &[Package<'_>], allowlist: &[(&str, &str)]) -> Vec<String> {
    let names: BTreeSet<_> = packages.iter().map(|p| p.name).collect();
    let mut errors = Vec::new();
    let layers: std::collections::BTreeMap<_, _> = LAYERS.iter().copied().collect();
    for name in layers.keys().filter(|name| !names.contains(**name)) {
        errors.push(format!("missing package: {name}"));
    }
    let mut forbidden = BTreeSet::new();
    for package in packages {
        let from = package.name;
        match package.kind {
            None => errors.push(format!("missing kind: {from}")),
            Some(k) if !KINDS.contains(&k) => errors.push(format!("unknown kind: {from} ({k})")),
            Some(_) => {}
        }
        let allowed = layers.get(from).copied().unwrap_or_else(|| {
            errors.push(format!("unknown package: {from}"));
            &[]
        });
        for &to in &package.deps {
            if names.contains(to) && !allowed.contains(&to) {
                forbidden.insert((from, to));
            }
        }
    }
    for &(from, to) in allowlist {
        if !forbidden.remove(&(from, to)) {
            errors.push(format!("stale allowlist: {from} -> {to}"));
        }
    }
    for (from, to) in forbidden {
        errors.push(format!("forbidden: {from} -> {to}"));
    }
    errors
}

pub fn entries(json: &str) -> impl Iterator<Item = &str> {
    let mut depth = 0;
    let mut quoted = false;
    let mut escaped = false;
    json[1..json.len() - 1]
        .split(move |c| {
            match c {
                _ if escaped => escaped = false,
                '\\' if quoted => escaped = true,
                '"' => quoted = !quoted,
                _ if quoted => {}
                '[' | '{' => depth += 1,
                ']' | '}' => depth -= 1,
                ',' if depth == 0 => return true,
                _ => {}
            }
            false
        })
        .map(str::trim)
        .filter(|s| !s.is_empty())
}

pub fn field<'a>(object: &'a str, key: &str) -> Option<&'a str> {
    if !object.starts_with('{') {
        return None;
    }
    entries(object).find_map(|entry| {
        let (name, value) = entry.split_once(':')?;
        (name.trim().trim_matches('"') == key).then(|| value.trim())
    })
}

fn name(object: &str) -> &str {
    field(object, "name").unwrap().trim_matches('"')
}

pub fn package(object: &str) -> Package<'_> {
    Package {
        name: name(object),
        kind: field(object, "metadata")
            .and_then(|m| field(m, "ccvcslib"))
            .and_then(|m| field(m, "kind"))
            .map(|k| k.trim_matches('"')),
        deps: entries(field(object, "dependencies").unwrap()).map(name).collect(),
    }
}
