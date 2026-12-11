//! Signature verdicts from real commits and the repository's SSH verification settings.

use std::fs;
use std::io::Write;
use std::path::Path;
use std::process::{Command, Stdio};

use ccvcslib::{CommitSignature, GitVcs, Revision, SignatureVerdict, Vcs, VcsError};
use crate::git_fixture::git_out;
use crate::test_repo::{git, init_repo, TempDir};

#[derive(Clone, Copy)]
enum Case { Unsigned, Unknown, AnnotatedTag, SignedTag, Tree, Allowed, NoSigners, NotAllowed, Tampered }

/// Whether a `PATH` entry holds `ssh-keygen` (`ssh-keygen.exe` on Windows). Looked up rather than run: Windows
/// OpenSSH's `ssh-keygen` does not exit on a usage probe such as `-?`.
fn ssh_keygen_on_path() -> bool {
    let name = if cfg!(windows) { "ssh-keygen.exe" } else { "ssh-keygen" };
    std::env::var_os("PATH")
        .is_some_and(|paths| std::env::split_paths(&paths).any(|entry| entry.join(name).is_file()))
}

fn generate_key(path: &Path, comment: &str) {
    // Stdin is closed: status() would otherwise inherit the stdin of the test, so ssh-keygen cannot wait on it.
    let status = Command::new("ssh-keygen")
        .args(["-q", "-t", "ed25519", "-N", "", "-C", comment, "-f"])
        .arg(path).stdin(Stdio::null()).status().unwrap();
    assert!(status.success(), "ssh-keygen failed");
}

fn signature_case(case: Case) {
    let tmp = TempDir::new("commit-signature");
    let repo = init_repo(&tmp.join("repo"));
    let vcs = GitVcs::default();
    match case {
        Case::Unsigned => {
            let id = Revision(git_out(&repo, &["rev-parse", "HEAD"]));
            assert_eq!(vcs.commit_signature(&repo, &id), Ok(CommitSignature {
                verdict: SignatureVerdict::Unsigned, signer: None, key: None,
            }));
            return;
        }
        Case::Unknown => {
            assert!(matches!(vcs.commit_signature(&repo, &Revision("1".repeat(40))), Err(VcsError::Failed(_))));
            return;
        }
        Case::AnnotatedTag | Case::Tree => {
            if matches!(case, Case::AnnotatedTag) { git(&repo, &["tag", "-a", "-m", "t", "t1"]); }
            let object = if matches!(case, Case::AnnotatedTag) { "t1" } else { "HEAD^{tree}" };
            let id = Revision(git_out(&repo, &["rev-parse", object]));
            assert_eq!(vcs.commit_signature(&repo, &id), Err(VcsError::Failed("not a commit".into())));
            return;
        }
        _ => {}
    }

    // SSH signing cannot hold on systems without ssh-keygen (spec section 13).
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
    let mut id = git_out(&repo, &["rev-parse", "HEAD"]);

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
    if matches!(case, Case::SignedTag) {
        let status = Command::new("git").current_dir(&repo).env("SSH_AUTH_SOCK", "")
            .args(["-c", "user.name=t", "-c", "user.email=t@t", "tag", "-s", "-m", "t", "t2"])
            .stdin(Stdio::null()).status().unwrap();
        assert!(status.success(), "signed tag failed");
        let id = Revision(git_out(&repo, &["rev-parse", "t2"]));
        assert_eq!(vcs.commit_signature(&repo, &id), Err(VcsError::Failed("not a commit".into())));
        return;
    }
    if matches!(case, Case::Tampered) {
        let raw = Command::new("git").current_dir(&repo).args(["cat-file", "commit", &id]).output().unwrap();
        assert!(raw.status.success());
        let mut bytes = raw.stdout;
        assert!(bytes.ends_with(b"original\n"));
        bytes.truncate(bytes.len() - b"original\n".len());
        bytes.extend_from_slice(b"changed\n");
        let mut child = Command::new("git").current_dir(&repo)
            .args(["hash-object", "-t", "commit", "-w", "--stdin"])
            .stdin(Stdio::piped()).stdout(Stdio::piped()).spawn().unwrap();
        child.stdin.take().unwrap().write_all(&bytes).unwrap();
        let output = child.wait_with_output().unwrap();
        assert!(output.status.success());
        id = String::from_utf8(output.stdout).unwrap().trim().to_string();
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
        // Git 2.56 prints U, an empty %GS, and the signing key's fingerprint as %GK.
        Case::NotAllowed => assert_eq!(result, CommitSignature {
            verdict: SignatureVerdict::GoodUnknownValidity, signer: None, key: Some(fingerprint),
        }),
        Case::Tampered => assert_eq!(result, CommitSignature {
            verdict: SignatureVerdict::Bad, signer: None, key: None,
        }),
        Case::Unsigned | Case::Unknown | Case::AnnotatedTag | Case::SignedTag | Case::Tree => unreachable!(),
    }
}

// Each table row is a separately reported test with its own repository.
macro_rules! signature_cases {
    ($($name:ident: $case:ident),+ $(,)?) => {
        $(#[test] fn $name() { signature_case(Case::$case); })+
    };
}

signature_cases! {
    commit_signature_unsigned: Unsigned,
    commit_signature_unknown: Unknown,
    commit_signature_annotated_tag: AnnotatedTag,
    commit_signature_signed_tag: SignedTag,
    commit_signature_tree: Tree,
    commit_signature_allowed: Allowed,
    commit_signature_no_signers: NoSigners,
    commit_signature_not_allowed: NotAllowed,
    commit_signature_tampered: Tampered,
}
