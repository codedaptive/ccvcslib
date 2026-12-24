use ccvcslib_data::VcsError;
use ccvcslib_data::FiredBound;
use std::process::ExitStatus;

#[derive(Debug, PartialEq)]
pub enum BoundedWait {
    Ended(Result<ExitStatus, VcsError>),
    GaveUp(FiredBound),
}
