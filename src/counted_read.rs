mod read;

use std::sync::atomic::AtomicU64;
use std::sync::Arc;

pub(crate) struct CountedRead<R> {
    pub(crate) inner: R,
    pub(crate) seen: Arc<AtomicU64>,
}
