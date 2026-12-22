// codechi:test zit
//! Signature verdicts from real commits and the repository's SSH verification settings.

use std::fs;
use std::process::{Command, Stdio};

use ccvcslib::{CommitSignature, GitVcs, Revision, SignatureVerdict, Vcs};
use crate::git_fixture::{generate_key, git_out, ssh_keygen_on_path};
use crate::test_repo::{git, init_repo, TempDir};

#[derive(Clone, Copy)]
enum Case { Allowed, NoSigners, NotAllowed }

fn signature_case(case: Case) {
    let tmp = TempDir::new("commit-signature");
    let repo = init_repo(&tmp.join("repo"));
    let vcs = GitVcs::default();
    if !ssh_keygen_on_path() { return; }
    let key = tmp.join("signing-key");
    let public = tmp.join("signing-key.pub");
    generate_key(&key, "signing");
    let fingerprint = Command::new("ssh-keygen").arg("-lf").arg(&public).args(["-E", "sha256"]).output().unwrap();
    assert!(fingerprint.status.success());
    let fingerprint = String::from_utf8(fingerprint.stdout).unwrap().split_whitespace().nth(1).unwrap().to_string();
    git(&repo, &["config", "gpg.format", "ssh"]);
    git(&repo, &["config", "user.signingkey", key.to_str().unwrap()]);
    let status = Command::new("git").current_dir(&repo).env("SSH_AUTH_SOCK", "")
        .args(["-c", "user.name=t", "-c", "user.email=t@t", "commit", "-q", "--allow-empty", "-S", "-m", "original"])
        .stdin(Stdio::null()).status().unwrap();
    assert!(status.success(), "signed commit failed");
    let id = git_out(&repo, &["rev-parse", "HEAD"]);

    if !matches!(case, Case::NoSigners) {
        let allowed = tmp.join("allowed-signers");
        let allowed_key = if matches!(case, Case::NotAllowed) {
            let other = tmp.join("other-key");
            generate_key(&other, "other");
            tmp.join("other-key.pub")
        } else { public };
        fs::write(&allowed, format!("signer@example.com {}", fs::read_to_string(allowed_key).unwrap())).unwrap();
        git(&repo, &["config", "gpg.ssh.allowedSignersFile", allowed.to_str().unwrap()]);
    }
    let result = vcs.commit_signature(&repo, &Revision(id)).unwrap();
    match case {
        Case::Allowed => assert_eq!(result, CommitSignature {
            verdict: SignatureVerdict::Good, signer: Some("signer@example.com".into()), key: Some(fingerprint),
        }),
        Case::NoSigners => {
            assert!(matches!(&result.verdict, SignatureVerdict::CannotCheck(s) if s.contains("gpg.ssh.allowedSignersFile")));
            assert_eq!((result.signer, result.key), (None, None));
        }
        Case::NotAllowed => assert_eq!(result, CommitSignature {
            verdict: SignatureVerdict::GoodUnknownValidity, signer: None, key: Some(fingerprint),
        }),
    }
}

macro_rules! signature_cases {
    ($($name:ident: $case:ident),+ $(,)?) => {
        $(#[test] fn $name() { signature_case(Case::$case); })+
    };
}

signature_cases! {
    commit_signature_allowed: Allowed,
    commit_signature_no_signers: NoSigners,
    commit_signature_not_allowed: NotAllowed,
}
