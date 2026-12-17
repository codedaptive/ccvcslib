// codechi:test zit
//! Configured signing against real git repositories and SSH keys.

use std::fs;
use std::path::Path;
use std::process::Command;
#[cfg(unix)]
use std::process::Stdio;

use ccvcslib::{CommitSignature, GitVcs, Person, Revision, SignatureVerdict, SignedCommitOutcome, Vcs, VcsError};
use crate::git_fixture::{generate_key, git_out, ssh_keygen_on_path};
use crate::test_repo::{git, init_repo, TempDir};

#[derive(Clone, Copy)]
enum TreeCase { Unset, Local, Global, LocalFalse, Yes, BadBoolean, MissingTree, MissingKey }

fn person() -> Person {
    Person { name: "Signer".into(), email: "signer@example.com".into(), date: "1700000000 +0000".into() }
}

fn configure_key(repo: &Path, tmp: &TempDir) -> String {
    let key = tmp.join("key");
    let public = tmp.join("key.pub");
    generate_key(&key, "signing");
    let output = Command::new("ssh-keygen").arg("-lf").arg(&public).args(["-E", "sha256"]).output().unwrap();
    assert!(output.status.success());
    let fingerprint = String::from_utf8(output.stdout).unwrap().split_whitespace().nth(1).unwrap().to_owned();
    let allowed = tmp.join("allowed-signers");
    fs::write(&allowed, format!("signer@example.com {}", fs::read_to_string(public).unwrap())).unwrap();
    git(repo, &["config", "gpg.format", "ssh"]);
    git(repo, &["config", "user.signingkey", key.to_str().unwrap()]);
    git(repo, &["config", "gpg.ssh.allowedSignersFile", allowed.to_str().unwrap()]);
    fingerprint
}

fn tree_case(case: TreeCase, test_name: &str) {
    if matches!(case, TreeCase::Local | TreeCase::Global | TreeCase::LocalFalse | TreeCase::Yes) && !ssh_keygen_on_path() { return; }
    const CHILD: &str = "CCVCSLIB_SIGNING_CONFIG_CHILD";
    if matches!(case, TreeCase::Global | TreeCase::LocalFalse | TreeCase::MissingKey | TreeCase::Unset)
        && std::env::var_os(CHILD).is_none() {
        let tmp = TempDir::new("signing-global");
        let global = tmp.join("global");
        let content = if matches!(case, TreeCase::Global | TreeCase::LocalFalse) { "[commit]\n gpgSign = true\n" } else { "" };
        fs::write(&global, content).unwrap();
        let output = Command::new(std::env::current_exe().unwrap())
            .args(["--exact", test_name]).env(CHILD, "1").env("GIT_CONFIG_GLOBAL", global)
            .env("GIT_CONFIG_NOSYSTEM", "1").env("LC_ALL", "C").output().unwrap();
        let stdout = String::from_utf8_lossy(&output.stdout);
        assert!(output.status.success() && stdout.contains("1 passed"), "{stdout}{}", String::from_utf8_lossy(&output.stderr));
        return;
    }
    let tmp = TempDir::new("signed-tree");
    let repo = init_repo(&tmp.join("repo"));
    let vcs = GitVcs::default();
    let tree = Revision(git_out(&repo, &["rev-parse", "HEAD^{tree}"]));
    let head = Revision(git_out(&repo, &["rev-parse", "HEAD"]));
    let parents = [head];
    let fingerprint = if matches!(case, TreeCase::Local | TreeCase::Global | TreeCase::LocalFalse | TreeCase::Yes) {
        Some(configure_key(&repo, &tmp))
    } else { None };
    match case {
        TreeCase::Unset | TreeCase::Global => git(&repo, &["config", "--unset", "commit.gpgsign"]),
        TreeCase::Local | TreeCase::MissingTree | TreeCase::MissingKey => git(&repo, &["config", "commit.gpgsign", "true"]),
        TreeCase::Yes => git(&repo, &["config", "commit.gpgsign", "yes"]),
        TreeCase::BadBoolean => git(&repo, &["config", "commit.gpgsign", "maybe"]),
        TreeCase::LocalFalse => git(&repo, &["config", "commit.gpgsign", "false"]),
    }
    if matches!(case, TreeCase::MissingKey) { git(&repo, &["config", "gpg.format", "ssh"]); }
    let tree = if matches!(case, TreeCase::MissingTree) { Revision("1".repeat(40)) } else { tree };
    let objects = ["cat-file", "--batch-all-objects", "--batch-check=%(objecttype)"];
    let before = git_out(&repo, &objects).lines().filter(|s| *s == "commit").count();
    let answer = vcs.commit_tree_signed_if_configured(&repo, &tree, &parents, "message", Some(person()), Some(person()));
    match case {
        TreeCase::BadBoolean => {
            let Err(VcsError::Failed(failure)) = answer else { panic!("{answer:?}") };
            assert!(failure.message.contains("bad boolean config value"), "{failure:?}");
            assert_eq!(git_out(&repo, &objects).lines().filter(|s| *s == "commit").count(), before);
        }
        TreeCase::MissingTree => {
            let expected = vcs.commit_tree(&repo, &tree, &parents, "message", Some(person()), Some(person()));
            assert!(matches!(expected, Err(VcsError::Failed(_))), "{expected:?}");
            assert_eq!(answer, expected.map(|commit| SignedCommitOutcome::Committed { commit, signed: false }));
        }
        TreeCase::MissingKey => {
            let Ok(SignedCommitOutcome::SigningFailed { output }) = answer else { panic!("{answer:?}") };
            assert!(output.to_lowercase().contains("user.signingkey"), "{output}");
        }
        _ => {
            let Ok(SignedCommitOutcome::Committed { commit, signed }) = answer else { panic!("{answer:?}") };
            let expected_signed = matches!(case, TreeCase::Local | TreeCase::Global | TreeCase::Yes);
            assert_eq!(signed, expected_signed);
            if signed {
                assert_eq!(vcs.commit_signature(&repo, &commit), Ok(CommitSignature {
                    verdict: SignatureVerdict::Good, signer: Some("signer@example.com".into()), key: fingerprint,
                }));
            } else {
                let expected = vcs.commit_tree(&repo, &tree, &parents, "message", Some(person()), Some(person())).unwrap();
                assert_eq!(commit, expected);
                let raw = git_out(&repo, &["cat-file", "commit", &commit.0]);
                assert!(!raw.lines().any(|line| line.starts_with("gpgsig ")), "{raw}");
            }
        }
    }
}

macro_rules! tree_cases {
    ($($name:ident: $case:ident),+ $(,)?) => { $(#[test] fn $name() {
        tree_case(TreeCase::$case, concat!("git_vcs_signed_commits::", stringify!($name)));
    })+ };
}
tree_cases! {
    commit_tree_unset: Unset,
    commit_tree_local_true: Local,
    commit_tree_global_true: Global,
    commit_tree_local_false_over_global: LocalFalse,
    commit_tree_yes: Yes,
    commit_tree_bad_boolean: BadBoolean,
    commit_tree_missing_tree: MissingTree,
    commit_tree_missing_key: MissingKey,
}

#[cfg(unix)]
#[test]
fn commit_tree_passphrase_key_has_no_terminal() {
    if !ssh_keygen_on_path() { return; }
    const CHILD: &str = "CCVCSLIB_SIGNING_PTY_CHILD";
    if std::env::var_os(CHILD).is_none() {
        let mut command = Command::new(std::env::current_exe().unwrap());
        command.args(["--exact", "git_vcs_signed_commits::commit_tree_passphrase_key_has_no_terminal"])
            .env(CHILD, "1").env("SSH_AUTH_SOCK", "").env("LC_ALL", "C");
        let output = crate::git_fixture::output_with_controlling_terminal(&mut command);
        let stdout = String::from_utf8_lossy(&output.stdout);
        assert!(output.status.success() && stdout.contains("1 passed"), "{stdout}{}", String::from_utf8_lossy(&output.stderr));
        return;
    }
    let tmp = TempDir::new("signing-pty");
    let repo = init_repo(&tmp.join("repo"));
    let key = tmp.join("key");
    let status = Command::new("ssh-keygen").args(["-q", "-t", "ed25519", "-N", "secret", "-f"])
        .arg(&key).stdin(Stdio::null()).status().unwrap();
    assert!(status.success());
    git(&repo, &["config", "commit.gpgsign", "true"]);
    git(&repo, &["config", "gpg.format", "ssh"]);
    git(&repo, &["config", "user.signingkey", key.to_str().unwrap()]);
    let tree = Revision(git_out(&repo, &["rev-parse", "HEAD^{tree}"]));
    let answer = GitVcs::default().commit_tree_signed_if_configured(&repo, &tree, &[], "message", None, None);
    let Ok(SignedCommitOutcome::SigningFailed { output }) = answer else { panic!("{answer:?}") };
    assert!(output.to_lowercase().contains("passphrase"), "{output}");
}

#[cfg(unix)]
#[derive(Clone, Copy)]
enum HookCase { Pass, Refuse, SignerFails, BadBoolean }

#[cfg(unix)]
fn hook_case(case: HookCase) {
    use std::os::unix::fs::PermissionsExt;
    use ccvcslib::{CommitHook, SignedHookedCommit};
    if matches!(case, HookCase::Pass) && !ssh_keygen_on_path() { return; }
    let tmp = TempDir::new("signed-hooks");
    let repo = init_repo(&tmp.join("repo"));
    let fingerprint = if matches!(case, HookCase::Pass) { Some(configure_key(&repo, &tmp)) } else { None };
    git(&repo, &["config", "gpg.format", "ssh"]);
    git(&repo, &["config", "commit.gpgsign", if matches!(case, HookCase::BadBoolean) { "maybe" } else { "true" }]);
    let signer_marker = repo.join("signer-ran");
    if !matches!(case, HookCase::Pass) {
        let signer = tmp.join("signer");
        fs::write(&signer, format!("#!/bin/sh\necho ran > '{}'\necho signer-failure >&2\nexit 1\n", signer_marker.display())).unwrap();
        fs::set_permissions(&signer, fs::Permissions::from_mode(0o755)).unwrap();
        git(&repo, &["config", "user.signingkey", "dummy"]);
        git(&repo, &["config", "gpg.ssh.program", signer.to_str().unwrap()]);
    }
    fs::write(repo.join("hook-file"), "hook content\n").unwrap();
    let hook_marker = repo.join("hook-ran");
    let pre = if matches!(case, HookCase::Refuse) { "echo refused; exit 7" } else { "git add hook-file" };
    let hook = repo.join(".git/hooks/pre-commit");
    fs::write(&hook, format!("#!/bin/sh\necho ran > '{}'\n{pre}\n", hook_marker.display())).unwrap();
    fs::set_permissions(&hook, fs::Permissions::from_mode(0o755)).unwrap();
    let hook = repo.join(".git/hooks/commit-msg");
    fs::write(&hook, "#!/bin/sh\nprintf 'edited message\\n' > \"$1\"\n").unwrap();
    fs::set_permissions(&hook, fs::Permissions::from_mode(0o755)).unwrap();
    let tree = Revision(git_out(&repo, &["rev-parse", "HEAD^{tree}"]));
    let answer = GitVcs::default().commit_with_hooks_signed_if_configured(&repo, &tree, &[], "original", None, None);
    match case {
        HookCase::Pass => {
            let Ok(SignedHookedCommit::Committed { commit, message, signed }) = answer else { panic!("{answer:?}") };
            assert!(signed);
            assert_eq!(message, "edited message\n");
            assert_eq!(git_out(&repo, &["show", &format!("{}:hook-file", commit.0)]), "hook content");
            assert_eq!(git_out(&repo, &["show", "-s", "--format=%B", &commit.0]), "edited message");
            assert_eq!(GitVcs::default().commit_signature(&repo, &commit), Ok(CommitSignature {
                verdict: SignatureVerdict::Good, signer: Some("signer@example.com".into()), key: fingerprint,
            }));
        }
        HookCase::Refuse => {
            let Ok(SignedHookedCommit::Refused { hook, exit, output }) = answer else { panic!("{answer:?}") };
            assert_eq!((hook, exit), (CommitHook::PreCommit, 7));
            assert!(output.contains("refused"));
            assert!(!signer_marker.exists());
        }
        HookCase::SignerFails => {
            let Ok(SignedHookedCommit::SigningFailed { output }) = answer else { panic!("{answer:?}") };
            assert!(output.contains("signer-failure"), "{output}");
            assert!(signer_marker.exists());
            assert!(hook_marker.exists());
        }
        HookCase::BadBoolean => {
            let Err(VcsError::Failed(failure)) = answer else { panic!("{answer:?}") };
            assert!(failure.message.contains("bad boolean config value"), "{failure:?}");
            assert!(!hook_marker.exists());
            assert!(!signer_marker.exists());
        }
    }
}

#[cfg(unix)]
macro_rules! hook_cases {
    ($($name:ident: $case:ident),+ $(,)?) => { $(#[test] fn $name() { hook_case(HookCase::$case); })+ };
}
#[cfg(unix)]
hook_cases! {
    commit_with_hooks_signed: Pass,
    commit_with_hooks_refused: Refuse,
    commit_with_hooks_signer_fails: SignerFails,
    commit_with_hooks_bad_boolean: BadBoolean,
}
