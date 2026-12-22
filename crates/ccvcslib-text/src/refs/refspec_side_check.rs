//! `refspec_side_check`: the refusal of a ref name git would read as refspec syntax.

use ccvcslib_data::VcsError;

/// Ok for a name holding none of `:`, `*` and `^`. Otherwise Failed("ref name not usable in a refspec: <name>") with
/// no exit status: in a refspec git would read `:` as the start of a second side, `*` as a glob and `^` as a
/// negation, so the name would ask for something other than the one ref. Run on every caller ref that goes into a
/// refspec, after `check_full_ref_name`.
pub(crate) fn refspec_side_check(name: &str) -> Result<(), VcsError> {
    if name.contains([':', '*', '^']) {
        return Err(VcsError::Failed(format!("ref name not usable in a refspec: {name}").into()));
    }
    Ok(())
}
