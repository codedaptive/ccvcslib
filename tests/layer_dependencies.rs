// codechi:test zit

use std::collections::BTreeSet;
use std::process::Command;

const DATA: &str = "ccvcslib-data";
const TEXT: &str = "ccvcslib-text";
const API: &str = "ccvcslib-api";
const RUN_API: &str = "ccvcslib-run-api";
const GIT_RUN: &str = "ccvcslib-git-run";
const QUESTIONS: &str = "ccvcslib-questions";
const ROOT: &str = "ccvcslib";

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
const ALLOWLIST: &[(&str, &str)] = &[("ccvcslib-questions", "ccvcslib-git-run")];

struct Package<'a> {
    name: &'a str,
    kind: Option<&'a str>,
    deps: Vec<&'a str>,
}

fn refusals(packages: &[Package<'_>], allowlist: &[(&str, &str)]) -> Vec<String> {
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

fn entries(json: &str) -> impl Iterator<Item = &str> {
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

fn field<'a>(object: &'a str, key: &str) -> Option<&'a str> {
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

fn package(object: &str) -> Package<'_> {
    Package {
        name: name(object),
        kind: field(object, "metadata")
            .and_then(|m| field(m, "ccvcslib"))
            .and_then(|m| field(m, "kind"))
            .map(|k| k.trim_matches('"')),
        deps: entries(field(object, "dependencies").unwrap()).map(name).collect(),
    }
}

#[test]
fn workspace_obeys_layer_dependencies() {
    let output = Command::new(env!("CARGO"))
        .args(["metadata", "--format-version", "1", "--no-deps", "--offline"])
        .arg("--manifest-path")
        .arg(concat!(env!("CARGO_MANIFEST_DIR"), "/Cargo.toml"))
        .output()
        .unwrap();
    assert!(output.status.success(), "{}", String::from_utf8_lossy(&output.stderr));
    let json = std::str::from_utf8(&output.stdout).unwrap().trim();
    let packages: Vec<_> = entries(field(json, "packages").unwrap()).map(package).collect();
    let errors = refusals(&packages, ALLOWLIST);
    assert!(errors.is_empty(), "{}", errors.join("\n"));
}

#[test]
fn layer_refusals() {
    let clean = || {
        vec![
            Package { name: DATA, kind: Some("data"), deps: vec![] },
            Package { name: TEXT, kind: Some("pure"), deps: vec![DATA] },
            Package { name: API, kind: Some("interface"), deps: vec![DATA] },
            Package { name: RUN_API, kind: Some("interface"), deps: vec![DATA] },
            Package { name: GIT_RUN, kind: Some("implementation"), deps: vec![DATA, TEXT, RUN_API] },
            Package { name: QUESTIONS, kind: Some("logic"), deps: vec![DATA, TEXT, RUN_API] },
            Package { name: ROOT, kind: Some("program"), deps: vec![DATA, TEXT, API, RUN_API, GIT_RUN, QUESTIONS, "libc"] },
        ]
    };
    type Change = fn(&mut Vec<Package<'static>>);
    type Row<'a> = (&'a str, Change, &'a [(&'a str, &'a str)], &'a [&'a str]);
    let cases: &[Row<'_>] = &[
        ("clean", |_| {}, &[], &[]),
        ("runner", |p| p[1].deps.push(GIT_RUN), &[], &["forbidden: ccvcslib-text -> ccvcslib-git-run"]),
        (
            "dev",
            |p| {
                p[0] = package(r#"{
                    "name":"ccvcslib-data", "metadata":{"ccvcslib":{"kind":"data"}},
                    "dependencies":[{"kind":"dev","name":"ccvcslib-text"}]
                }"#);
            },
            &[],
            &["forbidden: ccvcslib-data -> ccvcslib-text"],
        ),
        ("logic", |p| p[2].deps.push(QUESTIONS), &[], &["forbidden: ccvcslib-api -> ccvcslib-questions"]),
        ("allowlisted", |p| p[5].deps.extend([GIT_RUN, GIT_RUN]), ALLOWLIST, &[]),
        ("stale", |_| {}, ALLOWLIST, &["stale allowlist: ccvcslib-questions -> ccvcslib-git-run"]),
        ("missing kind", |p| p[0].kind = None, &[], &["missing kind: ccvcslib-data"]),
        ("unknown kind", |p| p[3].kind = Some("other"), &[], &["unknown kind: ccvcslib-run-api (other)"]),
        (
            "membership",
            |p| {
                p[6].name = "extra";
                p[6].deps.clear();
            },
            &[],
            &["missing package: ccvcslib", "unknown package: extra"],
        ),
    ];
    for &(case, change, exceptions, expected) in cases {
        let mut packages = clean();
        change(&mut packages);
        assert_eq!(refusals(&packages, exceptions), expected, "{case}");
    }
}
