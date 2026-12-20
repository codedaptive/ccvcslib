mod is_partial_copy;
#[cfg(test)]
mod is_partial_copy_tests;
mod run_folder;
#[cfg(test)]
mod run_folder_tests;

pub(crate) use run_folder::RunFolder;
pub(crate) use is_partial_copy::is_partial_copy;
