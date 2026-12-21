use crate::check_full_ref_name;
use ccvcslib_data::VcsError;

pub fn short_branch_name(branch: &str) -> Result<&str, VcsError> {
    check_full_ref_name(branch)?;
    match branch.strip_prefix("refs/heads/") {
        Some(short) if !short.is_empty() && !short.starts_with('-') => Ok(short),
        _ => Err(VcsError::Failed("not a branch ref".into())),
    }
}
