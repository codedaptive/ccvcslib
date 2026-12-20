// codechi:test zit

mod layer_support;

use layer_support::*;
use std::process::Command;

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
