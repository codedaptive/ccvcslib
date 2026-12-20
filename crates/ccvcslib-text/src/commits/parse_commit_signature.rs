//! `parse_commit_signature`: a commit's signature from `git log -1 --format=%G?%x00%GS%x00%GK`'s answer.

use ccvcslib_data::{CommitSignature, SignatureVerdict, VcsError};

/// `stdout` is three fields split on NUL, `%G?`, `%GS` and `%GK`, the last followed by the one newline git's tformat
/// adds (stripped; an answer without it is read the same). Other than three fields is Failed("unexpected log
/// answer"). An empty `%GS` or `%GK` is None; one not UTF-8 is Failed("signature field is not UTF-8"). `%G?` is one
/// letter: `G`, `B`, `U`, `X`, `Y` and `R` are their verdicts, `E` is CannotCheck with `stderr` as given, and `N` asks
/// `signed` once, since git prints `N` also for a signed commit it cannot check: a commit that holds a signature is
/// CannotCheck with `stderr`, one that holds none is Unsigned. Any other `%G?` is Failed naming it. `signed` runs
/// only for `N`.
pub fn parse_commit_signature(
    stdout: &[u8],
    stderr: &str,
    signed: impl FnOnce() -> Result<bool, VcsError>,
) -> Result<CommitSignature, VcsError> {
    let answer = stdout.strip_suffix(b"\n").unwrap_or(stdout);
    let fields: Vec<&[u8]> = answer.split(|&b| b == 0).collect();
    let [letter, signer, key] = *fields.as_slice() else {
        return Err(VcsError::Failed("unexpected log answer".into()));
    };
    let (signer, key) = (optional_text(signer)?, optional_text(key)?);
    let cannot_check = || SignatureVerdict::CannotCheck(stderr.to_string());
    let verdict = match letter {
        b"G" => SignatureVerdict::Good,
        b"B" => SignatureVerdict::Bad,
        b"U" => SignatureVerdict::GoodUnknownValidity,
        b"X" => SignatureVerdict::GoodExpiredSignature,
        b"Y" => SignatureVerdict::GoodExpiredKey,
        b"R" => SignatureVerdict::GoodRevokedKey,
        b"E" => cannot_check(),
        b"N" => match signed()? {
            true => cannot_check(),
            false => SignatureVerdict::Unsigned,
        },
        other => {
            let letter = String::from_utf8_lossy(other);
            return Err(VcsError::Failed(format!("unknown signature letter {letter}").into()));
        }
    };
    Ok(CommitSignature { verdict, signer, key })
}

/// A field as text, None when it is empty.
fn optional_text(field: &[u8]) -> Result<Option<String>, VcsError> {
    if field.is_empty() {
        return Ok(None);
    }
    String::from_utf8(field.to_vec())
        .map(Some)
        .map_err(|_| VcsError::Failed("signature field is not UTF-8".into()))
}
