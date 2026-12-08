use crate::cannot_read::cannot_read;
use crate::{VcsError, VcsFailure};
use std::io::{self, ErrorKind};
use std::path::Path;

#[test]
fn cannot_read_names_the_path_and_the_error() {
    let rows = [(
        "permission denied on a folder",
        Path::new("top/sub"),
        io::Error::new(ErrorKind::PermissionDenied, "denied"),
        "cannot read top/sub: denied",
    )];
    for (label, path, error, message) in rows {
        let expected = VcsError::Failed(VcsFailure { message: message.to_string(), exit_status: None });
        assert_eq!(cannot_read(path, error), expected, "{label}");
    }
}
