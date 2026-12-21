// codechi:test zit
use std::path::{Path, PathBuf};

use crate::git_fixture::git_out;
use crate::test_repo::{git, init_repo, own_config, TempDir};
use ccvcslib::{CallControl, GitVcs, Layer, LayerChange, LayerChangeKind, Lineage, Revision, Vcs, VcsError, VcsReads};

fn chain(tmp: &TempDir, behind: bool) -> PathBuf {
    let repo = init_repo(&tmp.join("repo"));
    git(&repo, &["branch", "-M", "develop"]);
    git(&repo, &["checkout", "-q", "--no-track", "-b", "zone"]);
    git(&repo, &["commit", "-q", "--allow-empty", "-m", "zone"]);
    git(&repo, &["branch", "--set-upstream-to=develop", "zone"]);
    git(&repo, &["checkout", "-q", "--no-track", "-b", "request"]);
    git(&repo, &["commit", "-q", "--allow-empty", "-m", "request"]);
    git(&repo, &["branch", "--set-upstream-to=zone", "request"]);
    if behind {
        git(&repo, &["checkout", "-q", "develop"]);
        git(&repo, &["commit", "-q", "--allow-empty", "-m", "develop ahead"]);
        git(&repo, &["checkout", "-q", "request"]);
    }
    repo
}

fn revision(repo: &Path, args: &[&str]) -> Revision {
    Revision(git_out(repo, args))
}

fn answer(dir: &Path) -> Lineage {
    let vcs = GitVcs::default();
    let under = vcs.under(CallControl::default());
    let result = VcsReads::lineage(&vcs, dir);
    assert_eq!(VcsReads::lineage(&under, dir), result);
    assert_eq!(Vcs::lineage(&vcs, dir), result);
    assert_eq!(Vcs::lineage(&under, dir), result);
    result.unwrap()
}

fn check_layers(behind: bool) {
    let tmp = TempDir::new("lineage-layers");
    let repo = chain(&tmp, behind);
    let develop = revision(&repo, &["rev-parse", "develop"]);
    let zone = revision(&repo, &["rev-parse", "zone"]);
    let request = revision(&repo, &["rev-parse", "request"]);
    let zone_base = revision(&repo, &["merge-base", "develop", "zone"]);
    let request_base = revision(&repo, &["merge-base", "zone", "request"]);
    if behind {
        assert_ne!(zone_base, develop);
    }
    let result = answer(&repo.join("src/deep"));
    assert_eq!(result.depth(), 2);
    assert_eq!(result, Lineage::Layers(vec![
        Layer { branch: Some("develop".into()), commit: develop, base: None, changes: vec![] },
        Layer { branch: Some("zone".into()), commit: zone, base: Some(zone_base), changes: vec![] },
        Layer { branch: Some("request".into()), commit: request, base: Some(request_base), changes: vec![] },
    ]));
    let vcs = GitVcs::default();
    let under = vcs.under(CallControl::default());
    let above = &["develop", "zone"];
    assert_eq!(VcsReads::lineage_along(&vcs, &repo, above), Ok(result.clone()));
    assert_eq!(VcsReads::lineage_along(&under, &repo, above), Ok(result.clone()));
    assert_eq!(Vcs::lineage_along(&vcs, &repo, above), Ok(result.clone()));
    assert_eq!(Vcs::lineage_along(&under, &repo, above), Ok(result));
}

macro_rules! layers_case {
    ($name:ident, $behind:expr) => {
        #[test]
        fn $name() { check_layers($behind); }
    };
}

layers_case!(lineage_three_layers, false);
layers_case!(lineage_zone_behind_develop, true);

#[test]
fn lineage_outside_repository_is_flat() {
    let tmp = TempDir::new("lineage-outside");
    for ancestor in tmp.path.ancestors() {
        assert!(!ancestor.join(".git").exists(), "repository ancestor: {}", ancestor.display());
    }
    let result = answer(&tmp.path);
    assert_eq!(result, Lineage::Flat);
    assert_eq!(result.depth(), 0);
    let vcs = GitVcs::default();
    assert_eq!(VcsReads::lineage_along(&vcs, &tmp.path, &[]), Ok(Lineage::Flat));
    assert_eq!(VcsReads::lineage_watch_paths(&vcs, &tmp.path), Ok(vec![]));
}

#[test]
fn lineage_missing_dir_is_not_a_working_copy() {
    let tmp = TempDir::new("lineage-missing");
    let missing = tmp.join("missing");
    let vcs = GitVcs::default();
    let under = vcs.under(CallControl::default());
    assert_eq!(VcsReads::lineage(&vcs, &missing), Err(VcsError::NotAWorkingCopy));
    assert_eq!(VcsReads::lineage(&under, &missing), Err(VcsError::NotAWorkingCopy));
    assert_eq!(Vcs::lineage(&vcs, &missing), Err(VcsError::NotAWorkingCopy));
    assert_eq!(Vcs::lineage(&under, &missing), Err(VcsError::NotAWorkingCopy));
    assert_eq!(VcsReads::lineage_along(&vcs, &missing, &[]), Err(VcsError::NotAWorkingCopy));
    assert_eq!(VcsReads::lineage_watch_paths(&vcs, &missing), Err(VcsError::NotAWorkingCopy));
}

fn check_selection(mode: &str, expected: &[Option<&str>]) {
    let tmp = TempDir::new("lineage-selection");
    let repo = chain(&tmp, false);
    for branch in ["zone", "request"] {
        git(&repo, &["config", "--unset", &format!("branch.{branch}.remote")]);
        git(&repo, &["config", "--unset", &format!("branch.{branch}.merge")]);
    }
    match mode {
        "parent" => {
            git(&repo, &["config", "branch.zone.ccvcslibParent", "develop"]);
            git(&repo, &["config", "branch.request.ccvcslibParent", "zone"]);
        }
        "trunk" | "detached" => {
            git(&repo, &["config", "ccvcslib.trunk", "develop"]);
            if mode == "detached" { git(&repo, &["checkout", "-q", "--detach"]); }
        }
        "none" => (),
        _ => panic!("unknown mode {mode}"),
    }
    let result = answer(&repo);
    assert_eq!(result.depth(), expected.len() - 1);
    let Lineage::Layers(layers) = result else { panic!("expected layers") };
    assert_eq!(layers.iter().map(|layer| layer.branch.as_deref()).collect::<Vec<_>>(), expected);
    let along = VcsReads::lineage_along(&GitVcs::default(), &repo, &["develop", "zone"]).unwrap();
    let Lineage::Layers(layers) = along else { panic!("expected layers") };
    assert_eq!(layers.iter().map(|layer| layer.branch.as_deref()).collect::<Vec<_>>(),
        vec![Some("develop"), Some("zone"), expected[expected.len() - 1]]);
}

macro_rules! selection_case {
    ($name:ident, $mode:expr, $expected:expr) => {
        #[test]
        fn $name() { check_selection($mode, $expected); }
    };
}

selection_case!(lineage_explicit_parents, "parent", &[Some("develop"), Some("zone"), Some("request")]);
selection_case!(lineage_trunk, "trunk", &[Some("develop"), Some("request")]);
selection_case!(lineage_no_parents, "none", &[Some("request")]);
selection_case!(lineage_detached_with_trunk, "detached", &[Some("develop"), None]);

fn change(repo: &Path, branch: &str, path: &str, kind: LayerChangeKind) -> LayerChange {
    let blob = if kind == LayerChangeKind::Deleted { None } else {
        Some(revision(repo, &["rev-parse", &format!("{branch}:{path}")]))
    };
    LayerChange { path: path.into(), kind, blob }
}

fn check_changes(behind: bool, sparse: bool) {
    use LayerChangeKind::{Added, Deleted, Modified};
    let tmp = TempDir::new("lineage-changes");
    let repo = init_repo(&tmp.join("repo"));
    git(&repo, &["branch", "-M", "develop"]);
    git(&repo, &["checkout", "-q", "--no-track", "-b", "zone"]);
    std::fs::create_dir(repo.join("z")).unwrap();
    std::fs::write(repo.join("z/file"), "renamed content\n").unwrap();
    std::fs::write(repo.join("gone"), "deleted content\n").unwrap();
    git(&repo, &["add", "-A"]);
    git(&repo, &["commit", "-q", "-m", "zone"]);
    git(&repo, &["branch", "--set-upstream-to=develop", "zone"]);
    git(&repo, &["checkout", "-q", "--no-track", "-b", "request"]);
    git(&repo, &["mv", "z/file", "z/renamed"]);
    git(&repo, &["rm", "-q", "gone"]);
    git(&repo, &["commit", "-q", "-m", "request"]);
    git(&repo, &["branch", "--set-upstream-to=zone", "request"]);
    if behind {
        git(&repo, &["checkout", "-q", "develop"]);
        std::fs::write(repo.join("README.md"), "newer develop content\n").unwrap();
        std::fs::write(repo.join("newer"), "newer file\n").unwrap();
        git(&repo, &["add", "-A"]);
        git(&repo, &["commit", "-q", "-m", "develop ahead"]);
        git(&repo, &["checkout", "-q", "request"]);
    }
    if sparse {
        git(&repo, &["sparse-checkout", "set", "--cone", "src"]);
        assert!(!repo.join("z/renamed").exists());
    }
    let result = answer(&repo);
    assert_eq!(VcsReads::lineage_along(&GitVcs::default(), &repo, &["develop", "zone"]), Ok(result.clone()));
    let Lineage::Layers(mut layers) = result else { panic!("expected layers") };
    assert_eq!(layers.len(), 3);
    assert!(layers[0].changes.is_empty());
    assert_eq!(layers[1].base, Some(revision(&repo, &["merge-base", "develop", "zone"])));
    if behind { assert_ne!(layers[1].base, Some(revision(&repo, &["rev-parse", "develop"]))); }
    let mut zone = vec![change(&repo, "zone", "gone", Added), change(&repo, "zone", "z/file", Added)];
    if behind {
        zone.push(change(&repo, "zone", "README.md", Modified));
        zone.push(change(&repo, "zone", "newer", Deleted));
    }
    let mut request = vec![change(&repo, "request", "gone", Deleted),
        change(&repo, "request", "z/file", Deleted), change(&repo, "request", "z/renamed", Added)];
    zone.sort_by(|a, b| a.path.cmp(&b.path));
    request.sort_by(|a, b| a.path.cmp(&b.path));
    layers[1].changes.sort_by(|a, b| a.path.cmp(&b.path));
    layers[2].changes.sort_by(|a, b| a.path.cmp(&b.path));
    assert_eq!(layers[1].changes, zone);
    assert_eq!(layers[2].changes, request);
}

macro_rules! changes_case {
    ($name:ident, $behind:expr, $sparse:expr) => {
        #[test]
        fn $name() { check_changes($behind, $sparse); }
    };
}

changes_case!(lineage_deleted_and_renamed, false, false);
changes_case!(lineage_behind_restores_parent_content, true, false);
changes_case!(lineage_sparse_includes_absent_paths, false, true);

fn unborn_repo(tmp: &TempDir) -> PathBuf {
    let repo = tmp.join("repo");
    std::fs::create_dir(&repo).unwrap();
    git(&repo, &["init", "-q"]);
    git(&repo, &["symbolic-ref", "HEAD", "refs/heads/main"]);
    own_config(&repo);
    repo
}

fn watch_snapshot(path: &Path) -> Vec<u8> {
    if path.is_dir() {
        let mut names: Vec<_> = std::fs::read_dir(path).unwrap()
            .map(|entry| entry.unwrap().file_name()).collect();
        names.sort();
        format!("{names:?}").into_bytes()
    } else {
        std::fs::read(path).unwrap()
    }
}

#[test]
fn lineage_watch_paths_see_first_commit_on_unborn_head() {
    let tmp = TempDir::new("lineage-watch-unborn");
    let repo = unborn_repo(&tmp);
    let vcs = GitVcs::default();
    let head_paths = Vcs::head_watch_paths(&vcs, &repo).unwrap();
    let result = Vcs::lineage_watch_paths(&vcs, &repo);
    assert!(result.is_ok(), "unborn HEAD must have watch paths: {result:?}");
    let paths = result.unwrap();
    assert!(head_paths.iter().all(|path| paths.contains(path)), "must include all HEAD watch paths");
    assert!(paths.iter().all(|path| path.exists()), "all watch paths must exist");
    let before: Vec<_> = paths.iter().map(|path| watch_snapshot(path)).collect();
    git(&repo, &["commit", "-q", "--allow-empty", "-m", "first"]);
    assert!(paths.iter().zip(before).any(|(path, old)| watch_snapshot(path) != old),
        "the first commit must change a watched path");
}

#[test]
fn lineage_watch_paths_detects_branch_and_config_changes() {
    let tmp = TempDir::new("lineage-watch");
    let repo = chain(&tmp, false);
    let vcs = GitVcs::default();
    let under = vcs.under(CallControl::default());
    for branch in ["develop", "zone", "request"] {
        let paths = VcsReads::lineage_watch_paths(&vcs, &repo).unwrap();
        assert_eq!(VcsReads::lineage_watch_paths(&under, &repo), Ok(paths.clone()));
        assert_eq!(Vcs::lineage_watch_paths(&vcs, &repo), Ok(paths.clone()));
        assert!(paths.iter().all(|path| path.exists()));
        let before: Vec<_> = paths.iter().map(|path| std::fs::read(path).unwrap()).collect();
        let tree = git_out(&repo, &["rev-parse", &format!("{branch}^{{tree}}")]);
        let commit = git_out(&repo, &["commit-tree", &tree, "-p", branch, "-m", "watch change"]);
        git(&repo, &["update-ref", &format!("refs/heads/{branch}"), &commit]);
        assert!(paths.iter().zip(before).any(|(path, old)| std::fs::read(path).unwrap() != old), "{branch}");
    }
    let paths = VcsReads::lineage_watch_paths(&vcs, &repo).unwrap();
    let before: Vec<_> = paths.iter().map(|path| std::fs::read(path).unwrap()).collect();
    git(&repo, &["config", "branch.request.ccvcslibParent", "develop"]);
    assert!(paths.iter().zip(before).any(|(path, old)| std::fs::read(path).unwrap() != old), "config");
}
