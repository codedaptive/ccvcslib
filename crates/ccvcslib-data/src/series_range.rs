//! `SeriesRange`: one series of commits, named by where it starts and ends.

use super::Revision;

/// The commits `tip` reaches and `base` does not: one series, as two series compared share or differ in their base.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SeriesRange {
    pub base: Revision,
    pub tip: Revision,
}
