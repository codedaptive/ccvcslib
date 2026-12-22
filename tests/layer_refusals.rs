// codechi:test zut

mod layer_support;

use layer_support::*;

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
        ("clean", |_| {}, ALLOWLIST, &[]),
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
        ("allowlisted", |p| p[5].deps.extend([GIT_RUN, GIT_RUN]), &[(QUESTIONS, GIT_RUN)], &[]),
        ("stale", |_| {}, &[(QUESTIONS, GIT_RUN)], &["stale allowlist: ccvcslib-questions -> ccvcslib-git-run"]),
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
